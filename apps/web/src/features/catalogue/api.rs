#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::model::{CatalogueView, GroupEntry, ItemEntry, ProfileText};
use crate::features::library::Way;
use crate::shared::error::AppError;
use crate::shared::i18n::Bilingual;

/// Maps a refused or failed use case to the answer the browser gets.
#[cfg(feature = "ssr")]
fn failure(error: resume_application::ResumeError, doing: &'static str) -> AppError {
    use resume_application::ResumeError;

    use crate::shared::error::Refusal;

    match error {
        ResumeError::AccessDenied(_) => AppError::forbidden(),
        ResumeError::UnknownEntry { .. } => AppError::not_found(),
        ResumeError::EntryInUse { presentation } => AppError::refused(Refusal::InUse(presentation)),
        ResumeError::GroupInUse => AppError::refused(Refusal::GroupInUse),
        ResumeError::Repository(error) => AppError::failed(&error, doing),
        refused => AppError::rule(&refused),
    }
}

#[cfg(feature = "ssr")]
impl From<Way> for resume_application::catalogue::Towards {
    fn from(way: Way) -> Self {
        match way {
            Way::Up => Self::Start,
            Way::Down => Self::End,
        }
    }
}

/// Runs a command of the catalogue, then has readers' pages forget what
/// they kept.
#[cfg(feature = "ssr")]
async fn run<C>(
    doing: &'static str,
    command: impl FnOnce(sk_kernel::Actor) -> C,
) -> Result<(), AppError>
where
    crate::server::CatalogueWriter:
        sk_kernel::CommandHandler<C, Error = resume_application::ResumeError>,
{
    use sk_kernel::{CommandHandler, ContentTopic};

    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .catalogue_writer
        .handle(command(actor().await?))
        .await
        .map_err(|error| failure(error, doing))?;
    state.cache.forget(ContentTopic::Resume);
    Ok(())
}

/// The profile, the skill groups and every item, in both languages.
#[server]
pub(crate) async fn fetch_catalogue() -> Result<CatalogueView, AppError> {
    use resume_application::catalogue::GetCatalogue;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let catalogue = app_state()?
        .get_catalogue
        .handle(GetCatalogue {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "read the catalogue"))?;
    Ok(catalogue.into())
}

/// Replaces the profile.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_profile(profile: Bilingual<ProfileText>) -> Result<(), AppError> {
    use resume_application::catalogue::SaveProfile;
    use resume_domain::OwnerProfile;

    use super::model::lines;

    let texts = profile.each(|text| {
        resume_domain::ProfileText::new(
            &text.title,
            &text.tagline,
            &text.summary,
            Some(&text.location),
            &lines(&text.highlights),
        )
        .map_err(|error| AppError::rule(&error))
    })?;
    let profile = OwnerProfile::new(texts).map_err(|error| AppError::rule(&error))?;
    run("save the profile", |actor| SaveProfile { actor, profile }).await
}

/// Saves an item: a new one, put last, without a slug.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_item(item: ItemEntry) -> Result<(), AppError> {
    use resume_application::catalogue::SaveItem;
    use resume_domain::{Angle, AngleText, ItemFacts, ItemText};
    use sk_kernel::{Period, YearMonth};

    use super::model::{lines, split};
    use crate::features::library::parsed;

    let written = |value: &str| Some(value.trim().to_owned()).filter(|value| !value.is_empty());

    let period = if item.kind.is_dated() {
        let ended = written(&item.ended)
            .map(|month| parsed::<YearMonth>(&month))
            .transpose()?;
        let period = Period::new(parsed(&item.started)?, ended);
        Some(period.map_err(|error| AppError::rule(&error))?)
    } else {
        None
    };

    let facts = ItemFacts {
        organisation: written(&item.organisation),
        period,
        group: written(&item.group)
            .map(|group| parsed(&group))
            .transpose()?,
        technologies: split(&item.technologies, ',')
            .iter()
            .map(|slug| parsed(slug))
            .collect::<Result<_, _>>()?,
        link: written(&item.link),
    };
    let texts = item.texts.each(|text| {
        ItemText::new(
            &text.title,
            Some(&text.subtitle),
            Some(&text.place),
            Some(&text.summary),
            &lines(&text.highlights),
        )
        .map_err(|error| AppError::rule(&error))
    })?;
    let angles = item
        .angles
        .iter()
        .map(|angle| {
            let texts = angle.texts.each(|text| {
                AngleText::new(Some(&text.summary), &lines(&text.highlights))
                    .map_err(|error| AppError::rule(&error))
            })?;
            Angle::new(parsed(&angle.name)?, texts).map_err(|error| AppError::rule(&error))
        })
        .collect::<Result<_, AppError>>()?;
    let slug = item.slug.as_deref().map(parsed).transpose()?;
    let kind = parsed(item.kind.code())?;
    run("save the catalogue item", |actor| SaveItem {
        actor,
        slug,
        kind,
        facts,
        texts,
        angles,
    })
    .await
}

/// Removes an item; refused while a presentation shows it.
#[server]
pub(crate) async fn remove_item(slug: String) -> Result<(), AppError> {
    use resume_application::catalogue::RemoveItem;

    use crate::features::library::parsed;

    let slug = parsed(&slug)?;
    run("remove the catalogue item", |actor| RemoveItem {
        actor,
        slug,
    })
    .await
}

/// Moves an item by one place among those shown with it.
#[server]
pub(crate) async fn move_item(slug: String, way: Way) -> Result<(), AppError> {
    use resume_application::catalogue::MoveEntry;

    use crate::features::library::parsed;

    let slug = parsed(&slug)?;
    run("move the catalogue item", |actor| MoveEntry {
        actor,
        slug,
        towards: way.into(),
    })
    .await
}

/// Names a skill group: a new one, put last, without a slug.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_skill_group(group: GroupEntry) -> Result<(), AppError> {
    use resume_application::catalogue::SaveSkillGroup;

    use crate::features::library::parsed;

    let slug = group.slug.as_deref().map(parsed).transpose()?;
    let names = group.names.each(|name| Ok::<_, AppError>(name.clone()))?;
    run("save the skill group", |actor| SaveSkillGroup {
        actor,
        slug,
        names,
    })
    .await
}

/// Removes a skill group; refused while a skill is in it.
#[server]
pub(crate) async fn remove_skill_group(slug: String) -> Result<(), AppError> {
    use resume_application::catalogue::RemoveSkillGroup;

    use crate::features::library::parsed;

    let slug = parsed(&slug)?;
    run("remove the skill group", |actor| RemoveSkillGroup {
        actor,
        slug,
    })
    .await
}

/// Moves a skill group by one place.
#[server]
pub(crate) async fn move_skill_group(slug: String, way: Way) -> Result<(), AppError> {
    use resume_application::catalogue::MoveSkillGroup;

    use crate::features::library::parsed;

    let slug = parsed(&slug)?;
    run("move the skill group", |actor| MoveSkillGroup {
        actor,
        slug,
        towards: way.into(),
    })
    .await
}
