use icondata_core::Icon as IconData;

/// What a message tells: something done, a piece of information, or a
/// failure. Each has its colour and its icon, never the colour alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Success,
    Info,
    Error,
}

impl Tone {
    pub(super) fn code(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Info => "info",
            Self::Error => "error",
        }
    }

    pub(super) fn icon(self) -> IconData {
        match self {
            Self::Success => icondata_lu::LuCircleCheck,
            Self::Info => icondata_lu::LuInfo,
            Self::Error => icondata_lu::LuCircleAlert,
        }
    }
}
