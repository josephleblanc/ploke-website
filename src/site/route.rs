#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Home,
}

impl Default for Route {
    fn default() -> Self {
        Self::Home
    }
}
