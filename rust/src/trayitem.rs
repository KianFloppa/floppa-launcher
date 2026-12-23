//! 3.12.2: the tray icon on KDE Plasma (org.kde.StatusNotifierItem), written here because ksni always hands the menu to
//! the desktop, which then draws it in its own style. Without a menu, Plasma tells us about the right click instead
//! (ContextMenu) and we open our own (traymenu_linux.rs).
use std::sync::Arc;
use std::time::Duration;
use zbus::blocking::{connection, fdo::DBusProxy, Connection};

pub enum Click {
    Left,
    Right(i32, i32),
}

struct Item {
    id: String,
    title: String,
    pix: Vec<(i32, i32, Vec<u8>)>,
    on: Arc<dyn Fn(Click) + Send + Sync>,
}

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    #[zbus(property)]
    fn category(&self) -> &str { "ApplicationStatus" }
    #[zbus(property)]
    fn id(&self) -> &str { &self.id }
    #[zbus(property)]
    fn title(&self) -> &str { &self.title }
    #[zbus(property)]
    fn status(&self) -> &str { "Active" }
    #[zbus(property)]
    fn window_id(&self) -> i32 { 0 }
    #[zbus(property)]
    fn icon_name(&self) -> &str { "" }
    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<(i32, i32, Vec<u8>)> { self.pix.clone() }
    #[zbus(property)]
    fn tool_tip(&self) -> (String, Vec<(i32, i32, Vec<u8>)>, String, String) { (String::new(), vec![], self.title.clone(), String::new()) }
    #[zbus(property)]
    fn item_is_menu(&self) -> bool { false }
    /// KDE's word for "this one has no menu for you"
    #[zbus(property)]
    fn menu(&self) -> zbus::zvariant::ObjectPath<'static> { zbus::zvariant::ObjectPath::from_static_str_unchecked("/NO_DBUSMENU") }

    fn activate(&self, _x: i32, _y: i32) { (self.on)(Click::Left) }
    fn secondary_activate(&self, _x: i32, _y: i32) {}
    fn context_menu(&self, x: i32, y: i32) { (self.on)(Click::Right(x, y)) }
    fn scroll(&self, _delta: i32, _orientation: &str) {}
    fn provide_xdg_activation_token(&self, _token: String) {}
}

const WATCHER: &str = "org.kde.StatusNotifierWatcher";

fn register(c: &Connection, name: &str) -> zbus::Result<()> {
    c.call_method(Some(WATCHER), "/StatusNotifierWatcher", Some(WATCHER), "RegisterStatusNotifierItem", &(name,)).map(|_| ())
}

/// Shows the icon and keeps it there (runs on its own thread). `rgba`: the picture, `w` x `h`.
pub fn run(id: &str, title: &str, rgba: Vec<u8>, w: i32, h: i32, on: Arc<dyn Fn(Click) + Send + Sync>) -> zbus::Result<()> {
    let mut data = rgba;
    for px in data.chunks_exact_mut(4) {
        px.rotate_right(1); // RGBA -> ARGB
    }
    let name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    let item = Item { id: id.into(), title: title.into(), pix: vec![(w, h, data)], on };
    let c = connection::Builder::session()?.serve_at("/StatusNotifierItem", item)?.name(name.as_str())?.build()?;
    // the tray's owner changes when Plasma restarts, and at login it may start after us: tell each new one about the icon
    let bus = DBusProxy::new(&c)?;
    let mut owner = String::new();
    loop {
        let now = bus.get_name_owner(WATCHER.try_into()?).map(|o| o.to_string()).unwrap_or_default();
        if now != owner && (now.is_empty() || register(&c, &name).is_ok()) {
            owner = now;
        }
        std::thread::sleep(Duration::from_secs(if owner.is_empty() { 1 } else { 5 }));
    }
}
