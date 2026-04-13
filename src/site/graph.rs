#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeKey(u64);

impl NodeKey {
    pub const fn static_hash(path: &'static str) -> Self {
        let bytes = path.as_bytes();
        let mut index = 0;
        let mut hash = 0xcbf29ce484222325;
        while index < bytes.len() {
            hash ^= bytes[index] as u64;
            hash = hash.wrapping_mul(0x100000001b3);
            index += 1;
        }
        Self(hash)
    }
}

pub trait UiNode: Copy {
    fn key(self) -> NodeKey;
    fn path(self) -> &'static str;
}

pub trait ContainerNode: UiNode {}
pub trait ControlNode: UiNode {}
pub trait ControlTargetNode: UiNode {}
pub trait InspectableNode: UiNode {}

pub trait CanContain<T: UiNode>: ContainerNode {}
pub trait CanControl<T: ControlTargetNode>: ControlNode {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SiteId(NodeKey);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShellId(NodeKey);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HeaderId(NodeKey);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HeaderNavId(NodeKey);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyId(NodeKey);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FooterId(NodeKey);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HeaderButtonId {
    key: NodeKey,
    kind: HeaderButtonKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SectionId {
    key: NodeKey,
    kind: SectionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeaderButtonKind {
    Product,
    Demo,
    Evals,
    Github,
    License,
    Contact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SectionKind {
    Hero,
    Demo,
    Explanation,
    Evals,
    Cta,
    MoreInfo,
}

pub const SITE: SiteId = SiteId(NodeKey::static_hash("site"));
pub const SHELL: ShellId = ShellId(NodeKey::static_hash("site::shell"));
pub const HEADER: HeaderId = HeaderId(NodeKey::static_hash("site::shell::header"));
pub const HEADER_NAV: HeaderNavId = HeaderNavId(NodeKey::static_hash("site::shell::header::nav"));
pub const BODY: BodyId = BodyId(NodeKey::static_hash("site::shell::body"));
pub const FOOTER: FooterId = FooterId(NodeKey::static_hash("site::shell::footer"));

pub const NAV_PRODUCT: HeaderButtonId = HeaderButtonId {
    key: NodeKey::static_hash("site::shell::header::nav::product"),
    kind: HeaderButtonKind::Product,
};
pub const NAV_DEMO: HeaderButtonId = HeaderButtonId {
    key: NodeKey::static_hash("site::shell::header::nav::demo"),
    kind: HeaderButtonKind::Demo,
};
pub const NAV_EVALS: HeaderButtonId = HeaderButtonId {
    key: NodeKey::static_hash("site::shell::header::nav::evals"),
    kind: HeaderButtonKind::Evals,
};
pub const NAV_GITHUB: HeaderButtonId = HeaderButtonId {
    key: NodeKey::static_hash("site::shell::header::nav::github"),
    kind: HeaderButtonKind::Github,
};
pub const NAV_LICENSE: HeaderButtonId = HeaderButtonId {
    key: NodeKey::static_hash("site::shell::header::nav::license"),
    kind: HeaderButtonKind::License,
};
pub const NAV_CONTACT: HeaderButtonId = HeaderButtonId {
    key: NodeKey::static_hash("site::shell::header::nav::contact"),
    kind: HeaderButtonKind::Contact,
};

pub const SECTION_HERO: SectionId = SectionId {
    key: NodeKey::static_hash("site::page::home::section::hero"),
    kind: SectionKind::Hero,
};
pub const SECTION_DEMO: SectionId = SectionId {
    key: NodeKey::static_hash("site::page::home::section::demo"),
    kind: SectionKind::Demo,
};
pub const SECTION_EXPLANATION: SectionId = SectionId {
    key: NodeKey::static_hash("site::page::home::section::explanation"),
    kind: SectionKind::Explanation,
};
pub const SECTION_EVALS: SectionId = SectionId {
    key: NodeKey::static_hash("site::page::home::section::evals"),
    kind: SectionKind::Evals,
};
pub const SECTION_CTA: SectionId = SectionId {
    key: NodeKey::static_hash("site::page::home::section::cta"),
    kind: SectionKind::Cta,
};
pub const SECTION_MORE_INFO: SectionId = SectionId {
    key: NodeKey::static_hash("site::page::home::section::more-info"),
    kind: SectionKind::MoreInfo,
};

macro_rules! impl_simple_node {
    ($ty:ty, $path:literal) => {
        impl UiNode for $ty {
            fn key(self) -> NodeKey {
                self.0
            }

            fn path(self) -> &'static str {
                $path
            }
        }
    };
}

impl_simple_node!(SiteId, "site");
impl_simple_node!(ShellId, "site::shell");
impl_simple_node!(HeaderId, "site::shell::header");
impl_simple_node!(HeaderNavId, "site::shell::header::nav");
impl_simple_node!(BodyId, "site::shell::body");
impl_simple_node!(FooterId, "site::shell::footer");

impl UiNode for HeaderButtonId {
    fn key(self) -> NodeKey {
        self.key
    }

    fn path(self) -> &'static str {
        match self.kind {
            HeaderButtonKind::Product => "site::shell::header::nav::product",
            HeaderButtonKind::Demo => "site::shell::header::nav::demo",
            HeaderButtonKind::Evals => "site::shell::header::nav::evals",
            HeaderButtonKind::Github => "site::shell::header::nav::github",
            HeaderButtonKind::License => "site::shell::header::nav::license",
            HeaderButtonKind::Contact => "site::shell::header::nav::contact",
        }
    }
}

impl UiNode for SectionId {
    fn key(self) -> NodeKey {
        self.key
    }

    fn path(self) -> &'static str {
        match self.kind {
            SectionKind::Hero => "site::page::home::section::hero",
            SectionKind::Demo => "site::page::home::section::demo",
            SectionKind::Explanation => "site::page::home::section::explanation",
            SectionKind::Evals => "site::page::home::section::evals",
            SectionKind::Cta => "site::page::home::section::cta",
            SectionKind::MoreInfo => "site::page::home::section::more-info",
        }
    }
}

impl ContainerNode for SiteId {}
impl ContainerNode for ShellId {}
impl ContainerNode for HeaderId {}
impl ContainerNode for HeaderNavId {}
impl ContainerNode for BodyId {}

impl InspectableNode for HeaderId {}
impl InspectableNode for HeaderNavId {}
impl InspectableNode for BodyId {}
impl InspectableNode for FooterId {}
impl InspectableNode for HeaderButtonId {}
impl InspectableNode for SectionId {}

impl ControlNode for HeaderButtonId {}
impl ControlTargetNode for SectionId {}

impl CanContain<ShellId> for SiteId {}
impl CanContain<HeaderId> for ShellId {}
impl CanContain<BodyId> for ShellId {}
impl CanContain<FooterId> for ShellId {}
impl CanContain<HeaderNavId> for HeaderId {}
impl CanContain<HeaderButtonId> for HeaderNavId {}
impl CanContain<SectionId> for BodyId {}

impl CanControl<SectionId> for HeaderButtonId {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contains<S, T>
where
    S: CanContain<T>,
    T: UiNode,
{
    pub source: S,
    pub target: T,
}

impl<S, T> Contains<S, T>
where
    S: CanContain<T>,
    T: UiNode,
{
    pub const fn new(source: S, target: T) -> Self {
        Self { source, target }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Controls<S, T>
where
    S: CanControl<T>,
    T: ControlTargetNode,
{
    pub source: S,
    pub target: T,
}

impl<S, T> Controls<S, T>
where
    S: CanControl<T>,
    T: ControlTargetNode,
{
    pub const fn new(source: S, target: T) -> Self {
        Self { source, target }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiNodeId {
    SiteNode(SiteId),
    ShellNode(ShellId),
    HeaderNode(HeaderId),
    HeaderNavNode(HeaderNavId),
    BodyNode(BodyId),
    FooterNode(FooterId),
    HeaderButtonNode(HeaderButtonId),
    SectionNode(SectionId),
    PrototypeNode(PrototypeNodeId),
}

impl UiNodeId {
    pub fn key(self) -> NodeKey {
        match self {
            Self::SiteNode(id) => id.key(),
            Self::ShellNode(id) => id.key(),
            Self::HeaderNode(id) => id.key(),
            Self::HeaderNavNode(id) => id.key(),
            Self::BodyNode(id) => id.key(),
            Self::FooterNode(id) => id.key(),
            Self::HeaderButtonNode(id) => id.key(),
            Self::SectionNode(id) => id.key(),
            Self::PrototypeNode(id) => id.key(),
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            Self::SiteNode(id) => id.path(),
            Self::ShellNode(id) => id.path(),
            Self::HeaderNode(id) => id.path(),
            Self::HeaderNavNode(id) => id.path(),
            Self::BodyNode(id) => id.path(),
            Self::FooterNode(id) => id.path(),
            Self::HeaderButtonNode(id) => id.path(),
            Self::SectionNode(id) => id.path(),
            Self::PrototypeNode(id) => id.path(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrototypeNodeId {
    Studies,
    Session,
    StudyCard(u8),
    Dynamic(DynamicPrototypeNodeId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DynamicPrototypeNodeId {
    kind: DynamicPrototypeNodeKind,
    slot: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DynamicPrototypeNodeKind {
    ExplanationNode,
}

impl DynamicPrototypeNodeId {
    pub const fn new(kind: DynamicPrototypeNodeKind, slot: u16) -> Self {
        Self { kind, slot }
    }

    pub const fn kind(self) -> DynamicPrototypeNodeKind {
        self.kind
    }

    pub const fn slot(self) -> u16 {
        self.slot
    }
}

impl UiNode for PrototypeNodeId {
    fn key(self) -> NodeKey {
        match self {
            Self::Studies => NodeKey::static_hash("prototype::studies"),
            Self::Session => NodeKey::static_hash("prototype::session"),
            Self::StudyCard(index) => NodeKey::static_hash(match index {
                0 => "prototype::study-card::0",
                1 => "prototype::study-card::1",
                2 => "prototype::study-card::2",
                3 => "prototype::study-card::3",
                4 => "prototype::study-card::4",
                5 => "prototype::study-card::5",
                6 => "prototype::study-card::6",
                7 => "prototype::study-card::7",
                8 => "prototype::study-card::8",
                9 => "prototype::study-card::9",
                10 => "prototype::study-card::10",
                11 => "prototype::study-card::11",
                _ => "prototype::study-card",
            }),
            Self::Dynamic(id) => dynamic_node_key(id),
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Studies => "prototype::studies",
            Self::Session => "prototype::session",
            Self::StudyCard(_) => "prototype::study-card",
            Self::Dynamic(id) => match id.kind {
                DynamicPrototypeNodeKind::ExplanationNode => "prototype::explanation-node",
            },
        }
    }
}

fn dynamic_node_key(id: DynamicPrototypeNodeId) -> NodeKey {
    let base = match id.kind {
        DynamicPrototypeNodeKind::ExplanationNode => {
            NodeKey::static_hash("prototype::explanation-node")
        }
    };

    let mut hash = base.0;
    let bytes = id.slot.to_le_bytes();
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u64;
        hash = hash.wrapping_mul(0x100000001b3);
        index += 1;
    }
    NodeKey(hash)
}

impl From<SiteId> for UiNodeId {
    fn from(id: SiteId) -> Self {
        Self::SiteNode(id)
    }
}

impl From<ShellId> for UiNodeId {
    fn from(id: ShellId) -> Self {
        Self::ShellNode(id)
    }
}

impl From<HeaderId> for UiNodeId {
    fn from(id: HeaderId) -> Self {
        Self::HeaderNode(id)
    }
}

impl From<HeaderNavId> for UiNodeId {
    fn from(id: HeaderNavId) -> Self {
        Self::HeaderNavNode(id)
    }
}

impl From<BodyId> for UiNodeId {
    fn from(id: BodyId) -> Self {
        Self::BodyNode(id)
    }
}

impl From<FooterId> for UiNodeId {
    fn from(id: FooterId) -> Self {
        Self::FooterNode(id)
    }
}

impl From<HeaderButtonId> for UiNodeId {
    fn from(id: HeaderButtonId) -> Self {
        Self::HeaderButtonNode(id)
    }
}

impl From<SectionId> for UiNodeId {
    fn from(id: SectionId) -> Self {
        Self::SectionNode(id)
    }
}

impl From<PrototypeNodeId> for UiNodeId {
    fn from(id: PrototypeNodeId) -> Self {
        Self::PrototypeNode(id)
    }
}
