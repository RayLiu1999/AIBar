//! 主面板：點選單列圖示時貼著圖示下方彈出；失焦、Esc 或再點一次圖示收起。
//! 面板只建立一次，不記位置；高度固定，寬度依總覽的排列方式。

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplication, NSColor, NSPopUpMenuWindowLevel, NSView, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::NSPoint;
use slint::winit_030::winit::event::{ElementState, WindowEvent};
use slint::winit_030::winit::keyboard::{KeyCode, PhysicalKey};
use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::{EventResult, WinitWindowAccessor};
use slint::{CloseRequestResponse, ComponentHandle, LogicalSize, Model, ModelRc, VecModel};

use super::tray::StatusItem;
use crate::config::WindowGeometry;
use crate::platform::columns_width;
use crate::{CardData, MainWindow};

/// 清單排列時的面板大小（需與 main_window.slint 的 preferred 尺寸一致）
const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 560.0;
/// 面板與圖示的距離、與螢幕左右邊緣的最小距離
const GAP: f64 = 4.0;
const MARGIN: f64 = 8.0;
const CORNER_RADIUS: f64 = 12.0;
/// 點圖示會讓面板先失焦而收起；這段時間內的同一次點擊不可又打開（macOS 26 以前）
const REOPEN_GUARD: Duration = Duration::from_millis(300);
/// 視窗要到下一輪事件迴圈才真正出現
const FOCUS_DELAY: Duration = Duration::from_millis(30);
/// 面板開著時，至少每隔這麼久直接要求 winit 重繪一次（見 `MainWindowHost::redraw_guard`）
const REDRAW_GUARD: Duration = Duration::from_millis(250);

fn ns_window(window: &slint::Window) -> Option<Retained<NSWindow>> {
    window
        .with_winit_window(|w| {
            let RawWindowHandle::AppKit(h) = w.window_handle().ok()?.as_raw() else {
                return None;
            };
            let view = unsafe { Retained::retain(h.ns_view.as_ptr().cast::<NSView>()) }?;
            view.window()
        })
        .flatten()
}

/// 讓本程式成為使用中的程式，並讓視窗取得鍵盤焦點
fn activate(window: &NSWindow) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    // activate() 需 macOS 14；本程式支援 13，且沒有 Dock 圖示時仍需強制取得焦點
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    window.makeKeyAndOrderFront(None);
}

/// 一般視窗（設定視窗）顯示後的處理：移到最前面，並支援 Cmd+W 關閉
pub fn after_show<T: ComponentHandle + 'static>(component: &T) {
    let command = Cell::new(false);
    let weak = component.as_weak();
    component.window().on_winit_window_event(move |_, event| match event {
        WindowEvent::ModifiersChanged(m) => {
            command.set(m.state().super_key());
            EventResult::Propagate
        }
        WindowEvent::KeyboardInput { event, .. }
            if command.get()
                && event.state == ElementState::Pressed
                && event.physical_key == PhysicalKey::Code(KeyCode::KeyW) =>
        {
            if let Some(c) = weak.upgrade() {
                let _ = c.hide();
            }
            EventResult::PreventDefault
        }
        _ => EventResult::Propagate,
    });
    let weak = component.as_weak();
    slint::Timer::single_shot(FOCUS_DELAY, move || {
        if let Some(window) = weak.upgrade().and_then(|c| ns_window(c.window())) {
            activate(&window);
        }
    });
}

pub struct MainWindowHost {
    me: Weak<Self>,
    window: MainWindow,
    cards: Rc<VecModel<CardData>>,
    item: RefCell<Weak<StatusItem>>,
    hidden_at: Cell<Option<Instant>>,
    on_shown: Box<dyn Fn()>,
    /// 面板開著時定期補一次重繪。Slint 1.18.1 在 macOS 以 NSView 的 CADisplayLink 驅動重繪，
    /// 且已有待處理的重繪時不再要求新的：面板轉圈時收起又立刻打開（再點一次圖示），
    /// display link 沒有恢復時，待處理的重繪永遠不會完成，畫面就停住、點了也不更新。
    /// winit 的重繪事件不經過 display link，Slint 收到後會畫一次並清除待處理的狀態。
    redraw_guard: slint::Timer,
}

impl MainWindowHost {
    /// 面板不記位置，因此不使用 `saved` 與 `on_hidden`
    pub fn new(
        _saved: Option<WindowGeometry>,
        on_refresh: impl Fn() + 'static,
        on_shown: impl Fn() + 'static,
        _on_hidden: impl Fn(WindowGeometry) + 'static,
    ) -> Result<Rc<Self>, slint::PlatformError> {
        let window = MainWindow::new()?;
        window.set_popover(true);
        let cards = Rc::new(VecModel::default());
        window.set_cards(ModelRc::from(cards.clone()));
        window.on_refresh_all(on_refresh);
        window.on_quit_requested(|| {
            let _ = slint::quit_event_loop();
        });

        Ok(Rc::new_cyclic(|weak: &Weak<Self>| {
            let w = weak.clone();
            window.on_hide_requested(move || {
                if let Some(host) = w.upgrade() {
                    host.hide();
                }
            });
            let w = weak.clone();
            window.window().on_close_requested(move || {
                if let Some(host) = w.upgrade() {
                    host.hide();
                }
                CloseRequestResponse::KeepWindowShown
            });
            let w = weak.clone();
            window.window().on_winit_window_event(move |_, event| {
                // 不在事件處理當中改變視窗
                let defer = |f: fn(&Self)| {
                    let w = w.clone();
                    slint::Timer::single_shot(Duration::ZERO, move || {
                        if let Some(host) = w.upgrade() {
                            f(&host);
                        }
                    });
                };
                match event {
                    WindowEvent::Focused(false) => defer(|host| host.hide()),
                    // Slint 1.18.1 收到這個事件會查詢視窗是否最大化，而 winit 0.30 查詢無邊框視窗時
                    // 會暫時加上標題列：面板貼著選單列，系統因此把它往下推 32pt 且不會推回。
                    // 面板不能最小化或最大化，軟體渲染器也只用它重畫，不需要這個事件。
                    WindowEvent::Occluded(_) => return EventResult::PreventDefault,
                    // 同樣會觸發查詢，但 Slint 需要它來調整大小（例如換到縮放比例不同的螢幕）：事後校正位置
                    WindowEvent::Resized(_) => defer(|host| host.reposition()),
                    _ => {}
                }
                EventResult::Propagate
            });
            Self {
                me: weak.clone(),
                window,
                cards,
                item: RefCell::default(),
                hidden_at: Cell::default(),
                on_shown: Box::new(on_shown),
                redraw_guard: slint::Timer::default(),
            }
        }))
    }

    /// 接上選單列圖示，用來定位
    pub(super) fn attach(&self, item: Weak<StatusItem>) {
        *self.item.borrow_mut() = item;
    }

    pub fn set_cards(&self, cards: Vec<CardData>) {
        self.cards.set_vec(cards);
    }

    /// Slint 視窗本身，用於設定其他屬性與回呼
    pub fn ui(&self) -> &MainWindow {
        &self.window
    }

    /// 目前的位置與大小（實體像素）
    pub fn geometry(&self) -> WindowGeometry {
        let pos = self.window.window().position();
        let size = self.window.window().size();
        WindowGeometry {
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
        }
    }

    /// 切換總覽的排列方式並調整面板寬度：並排時加寬到每張卡片一欄（不超出螢幕），
    /// 切回清單時還原
    pub fn set_columns(&self, columns: bool) {
        self.window.set_columns(columns);
        // 由面板上的按鈕觸發：不在事件處理當中改變視窗
        let me = self.me.clone();
        slint::Timer::single_shot(Duration::ZERO, move || {
            if let Some(host) = me.upgrade()
                && host.window.window().is_visible()
            {
                host.fit();
                host.reposition();
            }
        });
    }

    /// 依總覽的排列方式設定面板大小
    fn fit(&self) {
        let screen = self.item.borrow().upgrade().and_then(|i| i.anchor()).map(|(_, s)| s);
        let width = match screen {
            Some(screen) if self.window.get_columns() => {
                let available = (screen.size.width - 2.0 * MARGIN) as f32;
                columns_width(self.cards.row_count()).min(available).max(WIDTH)
            }
            _ => WIDTH,
        };
        self.window.window().set_size(LogicalSize::new(width, HEIGHT));
    }

    /// 點圖示切換（macOS 26 以前）
    pub(super) fn toggle(&self) {
        let just_hidden = self.hidden_at.get().is_some_and(|t| t.elapsed() < REOPEN_GUARD);
        if self.window.window().is_visible() {
            self.hide();
        } else if !just_hidden {
            self.show();
        }
    }

    pub(super) fn show(&self) {
        let was_visible = self.window.window().is_visible();
        self.fit();
        if let Err(e) = self.window.show() {
            log!("[面板] 顯示失敗：{e}");
            return;
        }
        match ns_window(self.window.window()) {
            Some(window) => {
                style(&window);
                self.place(&window);
                activate(&window);
            }
            None => log!("[面板] 取不到 NSWindow"),
        }
        self.request_winit_redraw();
        let me = self.me.clone();
        self.redraw_guard
            .start(slint::TimerMode::Repeated, REDRAW_GUARD, move || {
                if let Some(host) = me.upgrade() {
                    host.request_winit_redraw();
                }
            });
        if !was_visible {
            (self.on_shown)();
        }
    }

    /// 繞過 Slint 的 display link，直接請 winit 送出重繪事件
    fn request_winit_redraw(&self) {
        self.window.window().with_winit_window(|w| w.request_redraw());
    }

    pub(super) fn hide(&self) {
        if !self.window.window().is_visible() {
            return;
        }
        self.hidden_at.set(Some(Instant::now()));
        self.redraw_guard.stop();
        let _ = self.window.hide();
        let item = self.item.borrow().upgrade();
        if let Some(item) = item {
            item.cancel_session();
        }
        return_focus();
    }

    /// 面板開著時重新定位
    fn reposition(&self) {
        if self.window.window().is_visible()
            && let Some(window) = ns_window(self.window.window())
        {
            self.place(&window);
        }
    }

    /// 置於圖示正下方並水平置中，不超出圖示所在的螢幕
    fn place(&self, window: &NSWindow) {
        let Some((icon, screen)) = self.item.borrow().upgrade().and_then(|i| i.anchor()) else {
            log!("[面板] 取不到圖示位置");
            return;
        };
        let width = window.frame().size.width;
        let right = screen.origin.x + screen.size.width - width - MARGIN;
        let x = (icon.origin.x + (icon.size.width - width) / 2.0)
            .min(right)
            .max(screen.origin.x + MARGIN);
        window.setFrameTopLeftPoint(NSPoint::new(x, icon.origin.y - GAP));
        window.invalidateShadow();
    }
}

/// 面板外觀：浮在其他視窗上、可出現在全螢幕 App 上、圓角、固定大小
fn style(window: &NSWindow) {
    window.setStyleMask(window.styleMask() & !NSWindowStyleMask::Resizable);
    window.setLevel(NSPopUpMenuWindowLevel);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::MoveToActiveSpace
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Transient,
    );
    window.setMovable(false);
    window.setHasShadow(true);
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    if let Some(view) = window.contentView() {
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            layer.setCornerRadius(CORNER_RADIUS);
            layer.setMasksToBounds(true);
        }
    }
}

/// 面板收起後把焦點還給原本的程式；設定視窗開著時不動
fn return_focus() {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    let other_visible = app.windows().iter().any(|w| w.isVisible() && w.canBecomeMainWindow());
    if app.isActive() && !other_visible {
        app.hide(None);
    }
}
