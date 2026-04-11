#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SurfaceId {
    Header,
    Body,
    Footer,
}

impl SurfaceId {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub const fn grid_id(self) -> &'static str {
        match self {
            Self::Header => "ploke-header",
            Self::Body => "ploke-body",
            Self::Footer => "ploke-footer",
        }
    }
}
