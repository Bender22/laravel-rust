use laravel::config::Section;

use crate::config::desktop::Desktop;

pub async fn heartbeat(desktop: Section<Desktop>) -> laravel::Result<&'static str> {
    if !desktop.enabled {
        return Err(laravel::abort(404));
    }

    std::fs::write("storage/app/desktop-heartbeat", b"active")?;

    Ok("ok")
}
