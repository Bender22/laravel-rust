use laravel::config::Section;

use crate::config::desktop::Desktop;

pub async fn heartbeat(desktop: Section<Desktop>) -> laravel::Result<&'static str> {
    if !desktop.enabled {
        return Err(laravel::abort(404));
    }

    std::fs::write("storage/app/desktop-heartbeat", b"active")?;

    Ok("ok")
}

pub async fn close(desktop: Section<Desktop>) -> laravel::Result<&'static str> {
    if !desktop.enabled {
        return Err(laravel::abort(404));
    }

    std::fs::write("storage/app/desktop-close-signal", b"closing")?;

    Ok("ok")
}

pub async fn open(desktop: Section<Desktop>) -> laravel::Result<&'static str> {
    if !desktop.enabled {
        return Err(laravel::abort(404));
    }

    match std::fs::remove_file("storage/app/desktop-close-signal") {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }

    Ok("ok")
}
