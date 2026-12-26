//! The lines of the home and method pages the owner may rewrite. The code
//! keeps the structure: which spots exist, on which page, and what each
//! says until it is rewritten (the locale files).

use crate::i18n::{Locale, td_string};

/// A page whose lines are rewritten one by one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopyPage {
    Home,
    Method,
}

/// What a spot is in its group, which names its field in the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Heading,
    Lede,
    Body,
    /// A phrase the pencil writes at the top of the home page.
    Phrase,
    Years,
    Role,
    Value,
    Label,
    Output,
}

impl Part {
    /// What its field is called.
    pub(crate) fn name(self) -> fn(Locale) -> &'static str {
        match self {
            Self::Heading => |locale| td_string!(locale, pages.parts.heading),
            Self::Lede => |locale| td_string!(locale, pages.parts.lede),
            Self::Body => |locale| td_string!(locale, pages.parts.body),
            Self::Phrase => |locale| td_string!(locale, pages.parts.phrase),
            Self::Years => |locale| td_string!(locale, pages.parts.years),
            Self::Role => |locale| td_string!(locale, pages.parts.role),
            Self::Value => |locale| td_string!(locale, pages.parts.value),
            Self::Label => |locale| td_string!(locale, pages.parts.label),
            Self::Output => |locale| td_string!(locale, pages.parts.output),
        }
    }

    /// Whether its field takes the whole width: a date and its role, a
    /// figure and its label sit side by side.
    pub(crate) fn is_whole(self) -> bool {
        !matches!(self, Self::Years | Self::Role | Self::Value | Self::Label)
    }

    /// Whether it is a paragraph rather than a line.
    pub(crate) fn is_long(self) -> bool {
        matches!(self, Self::Lede | Self::Body)
    }
}

/// Declares the spots, in the order of the editor: the group a spot is
/// shown in, what it is there, and its key in the locale files, which is
/// also the name it is stored under.
macro_rules! spots {
    ($($spot:ident = $group:ident $part:ident $page:ident . $first:ident $(. $rest:ident)*;)+) => {
        /// A line the owner may rewrite.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(crate) enum Spot {
            $($spot,)+
        }

        impl Spot {
            pub(crate) const ALL: &[Self] = &[$(Self::$spot,)+];

            /// The name it is stored under.
            pub(crate) fn key(self) -> &'static str {
                match self {
                    $(Self::$spot => concat!(
                        stringify!($page), ".", stringify!($first) $(, ".", stringify!($rest))*
                    ),)+
                }
            }

            /// What it says until the owner rewrites it.
            pub(crate) fn standard(self, locale: Locale) -> &'static str {
                match self {
                    $(Self::$spot => td_string!(locale, $page.$first $(.$rest)*),)+
                }
            }

            pub(crate) fn group(self) -> SpotGroup {
                match self {
                    $(Self::$spot => SpotGroup::$group,)+
                }
            }

            pub(crate) fn part(self) -> Part {
                match self {
                    $(Self::$spot => Part::$part,)+
                }
            }
        }
    };
}

spots! {
    HomeLede = Hero Lede home.lede;
    PhraseDesign = Hero Phrase home.phrases.design;
    PhraseCode = Hero Phrase home.phrases.code;
    PhraseRun = Hero Phrase home.phrases.run;
    InterfaceHeading = Interface Heading home.interface.heading;
    InterfaceBody = Interface Body home.interface.body;
    ApiHeading = Api Heading home.api.heading;
    ApiBody = Api Body home.api.body;
    DomainHeading = Domain Heading home.domain.heading;
    DomainBody = Domain Body home.domain.body;
    YearsValue = Domain Value home.figures.years.value;
    YearsLabel = Domain Label home.figures.years.label;
    TeamValue = Domain Value home.figures.team.value;
    TeamLabel = Domain Label home.figures.team.label;
    DataHeading = Data Heading home.data.heading;
    DataBody = Data Body home.data.body;
    BackHeading = Back Heading home.back.heading;
    BackBody = Back Body home.back.body;
    DegreeYears = Back Years home.log.degree.years;
    DegreeRole = Back Role home.log.degree.role;
    FrontendYears = Back Years home.log.frontend.years;
    FrontendRole = Back Role home.log.frontend.role;
    LeadYears = Back Years home.log.lead.years;
    LeadRole = Back Role home.log.lead.role;
    FullStackYears = Back Years home.log.full_stack.years;
    FullStackRole = Back Role home.log.full_stack.role;
    ConsultantYears = Back Years home.log.consultant.years;
    ConsultantRole = Back Role home.log.consultant.role;
    LongLoopHeading = LongLoop Heading home.long_loop.heading;
    LongLoopBody = LongLoop Body home.long_loop.body;
    ResponseHeading = Response Heading home.response.heading;
    ResponseBody = Response Body home.response.body;
    ContactHeading = Contact Heading home.contact.heading;
    ContactBody = Contact Body home.contact.body;
    MethodHeading = MethodHead Heading method.heading;
    MethodLede = MethodHead Lede method.lede;
    VisionTitle = Vision Heading method.steps.vision.title;
    VisionBody = Vision Body method.steps.vision.body;
    VisionOutput = Vision Output method.steps.vision.output;
    ImpactTitle = Impact Heading method.steps.impact_mapping.title;
    ImpactBody = Impact Body method.steps.impact_mapping.body;
    ImpactOutput = Impact Output method.steps.impact_mapping.output;
    PersonasTitle = Personas Heading method.steps.personas.title;
    PersonasBody = Personas Body method.steps.personas.body;
    PersonasOutput = Personas Output method.steps.personas.output;
    EventStormingTitle = EventStorming Heading method.steps.event_storming.title;
    EventStormingBody = EventStorming Body method.steps.event_storming.body;
    EventStormingOutput = EventStorming Output method.steps.event_storming.output;
    StoryMappingTitle = StoryMapping Heading method.steps.story_mapping.title;
    StoryMappingBody = StoryMapping Body method.steps.story_mapping.body;
    StoryMappingOutput = StoryMapping Output method.steps.story_mapping.output;
    ExampleMappingTitle = ExampleMapping Heading method.steps.example_mapping.title;
    ExampleMappingBody = ExampleMapping Body method.steps.example_mapping.body;
    ExampleMappingOutput = ExampleMapping Output method.steps.example_mapping.output;
    DeliveryTitle = Delivery Heading method.steps.delivery.title;
    DeliveryBody = Delivery Body method.steps.delivery.body;
    DeliveryOutput = Delivery Output method.steps.delivery.output;
    MonitoringTitle = Monitoring Heading method.steps.monitoring.title;
    MonitoringBody = Monitoring Body method.steps.monitoring.body;
    MonitoringOutput = Monitoring Output method.steps.monitoring.output;
    LoopHeading = Loop Heading method.loop_heading;
    LoopBody = Loop Body method.loop_body;
}

/// The part of a page some spots sit in, in the order of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpotGroup {
    Hero,
    Interface,
    Api,
    Domain,
    Data,
    Back,
    LongLoop,
    Response,
    Contact,
    MethodHead,
    Vision,
    Impact,
    Personas,
    EventStorming,
    StoryMapping,
    ExampleMapping,
    Delivery,
    Monitoring,
    Loop,
}

impl SpotGroup {
    const ALL: [Self; 19] = [
        Self::Hero,
        Self::Interface,
        Self::Api,
        Self::Domain,
        Self::Data,
        Self::Back,
        Self::LongLoop,
        Self::Response,
        Self::Contact,
        Self::MethodHead,
        Self::Vision,
        Self::Impact,
        Self::Personas,
        Self::EventStorming,
        Self::StoryMapping,
        Self::ExampleMapping,
        Self::Delivery,
        Self::Monitoring,
        Self::Loop,
    ];

    /// The groups of a page, in its order.
    pub(crate) fn of(page: CopyPage) -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .filter(move |group| group.page() == page)
    }

    fn page(self) -> CopyPage {
        match self {
            Self::Hero
            | Self::Interface
            | Self::Api
            | Self::Domain
            | Self::Data
            | Self::Back
            | Self::LongLoop
            | Self::Response
            | Self::Contact => CopyPage::Home,
            _ => CopyPage::Method,
        }
    }

    pub(crate) fn spots(self) -> impl Iterator<Item = Spot> {
        Spot::ALL
            .iter()
            .copied()
            .filter(move |spot| spot.group() == self)
    }

    /// Its line that is this `part`, for the parts said once.
    pub(crate) fn spot(self, part: Part) -> Option<Spot> {
        self.spots().find(|spot| spot.part() == part)
    }

    /// Its name in the editor: what the page itself shows above it.
    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Hero | Self::MethodHead => td_string!(locale, pages.hero),
            Self::Interface => td_string!(locale, home.interface.layer),
            Self::Api => td_string!(locale, home.api.layer),
            Self::Domain => td_string!(locale, home.domain.layer),
            Self::Data => td_string!(locale, home.data.layer),
            Self::Back => td_string!(locale, home.back.layer),
            Self::LongLoop => td_string!(locale, home.long_loop.layer),
            Self::Response => td_string!(locale, home.response.layer),
            Self::Contact => td_string!(locale, home.contact.layer),
            Self::Vision => Spot::VisionTitle.standard(locale),
            Self::Impact => Spot::ImpactTitle.standard(locale),
            Self::Personas => Spot::PersonasTitle.standard(locale),
            Self::EventStorming => Spot::EventStormingTitle.standard(locale),
            Self::StoryMapping => Spot::StoryMappingTitle.standard(locale),
            Self::ExampleMapping => Spot::ExampleMappingTitle.standard(locale),
            Self::Delivery => Spot::DeliveryTitle.standard(locale),
            Self::Monitoring => Spot::MonitoringTitle.standard(locale),
            Self::Loop => Spot::LoopHeading.standard(locale),
        }
    }
}

impl CopyPage {
    /// The name the journal keeps.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Method => "method",
        }
    }

    /// How the workshop names it.
    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Home => td_string!(locale, header.home),
            Self::Method => td_string!(locale, header.method),
        }
    }

    /// The page's spots, in the order of the editor.
    #[cfg(any(test, feature = "ssr"))]
    pub(crate) fn spots(self) -> impl Iterator<Item = Spot> {
        SpotGroup::of(self).flat_map(SpotGroup::spots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spot_is_stored_under_its_page() {
        assert_eq!(Spot::InterfaceHeading.key(), "home.interface.heading");
        let mut seen = 0;

        for page in [CopyPage::Home, CopyPage::Method] {
            for spot in page.spots() {
                assert!(
                    spot.key().starts_with(&format!("{}.", page.code())),
                    "{spot:?}"
                );
                seen += 1;
            }
        }

        assert_eq!(seen, Spot::ALL.len());
    }

    #[test]
    #[cfg(feature = "ssr")]
    fn every_spot_has_a_name_the_context_accepts() {
        for spot in Spot::ALL {
            assert!(
                spot.key().parse::<site_domain::CopySpot>().is_ok(),
                "{spot:?}"
            );
        }
    }
}
