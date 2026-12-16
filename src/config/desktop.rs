use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Desktop {
    #[env("DESKTOP_MODE", default = false)]
    pub enabled: bool,
}
