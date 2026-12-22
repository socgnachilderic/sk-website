/// One suggestion of a combobox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Choice {
    /// What identifies it: a country code, a city id.
    pub(crate) key: String,
    /// What the field shows once it is picked.
    pub(crate) label: String,
    /// What tells it apart in the list: a region, a dial code.
    pub(crate) detail: Option<String>,
    /// What comes before it: a flag.
    pub(crate) lead: Option<String>,
}
