// SPDX-License-Identifier: Apache-2.0
//! Resursele kitului, încorporate în program: nimic nu se citește de pe disc sau din rețea la pornire.
pub const STORES: &str = include_str!("../../gui/stores.json");
pub const GUIDES: &str = include_str!("../../gui/guides.json");
pub const RECOVERY: &str = include_str!("../../gui/recovery.json");
pub const INDEX_HTML: &str = include_str!("../../gui/index.html");
pub const SIGN_YML: &str = include_str!("../../templates/pecete-sign.yml");
pub const INSTALL_SH: &str = include_str!("../../templates/install.sh.tpl");
pub const INSTALL_PS1: &str = include_str!("../../templates/install.ps1.tpl");
/// Șabloanele de publicare, după numele fișierului.
pub fn publish_template(name: &str) -> Option<&'static str> {
    Some(match name {
        "altstore.yml" => include_str!("../../templates/publish/altstore.yml"),
        "appstore.yml" => include_str!("../../templates/publish/appstore.yml"),
        "extensions.yml" => include_str!("../../templates/publish/extensions.yml"),
        "galaxy.yml" => include_str!("../../templates/publish/galaxy.yml"),
        "huawei.yml" => include_str!("../../templates/publish/huawei.yml"),
        "itch.yml" => include_str!("../../templates/publish/itch.yml"),
        "msix.yml" => include_str!("../../templates/publish/msix.yml"),
        "msstore.yml" => include_str!("../../templates/publish/msstore.yml"),
        "play.yml" => include_str!("../../templates/publish/play.yml"),
        "snap.yml" => include_str!("../../templates/publish/snap.yml"),
        "winget.yml" => include_str!("../../templates/publish/winget.yml"),
        _ => return None,
    })
}
pub const STATUS_YML: &str = include_str!("../../templates/pecete-status.yml");
pub const STATUS_MJS: &str = include_str!("../../status.mjs");
pub fn channel_template(name: &str) -> Option<&'static str> {
    Some(match name {
        "mirror" => include_str!("../../templates/channels/mirror.yml"),
        "fdroid-repo" => include_str!("../../templates/channels/fdroid-repo.yml"),
        _ => return None,
    })
}
