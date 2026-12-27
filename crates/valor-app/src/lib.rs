pub mod ipc;
pub mod metadata;
pub mod shell_app;

#[cfg(windows)]
mod credentials;
#[cfg(not(windows))]
mod credentials {
    //! Development builds off Windows keep no credential.
    pub fn read() -> String {
        String::new()
    }
    pub fn save(_: &str) -> bool {
        false
    }
}
