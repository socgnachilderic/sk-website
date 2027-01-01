//! What the discussion context asks of the others, through the port it
//! declares: names from the identity context, what is commented from the
//! blog and the clients' testimonials, and the emails around a comment.

use std::sync::Arc;

use blog_application::queries::{BlogQueryHandler, NameWriting, WritingName};
use blog_infrastructure::postgres::PgBlogRepository;
use client_application::{FeedbackName, NameFeedback};
use discussion_application::{DiscussionHost, Notice, NoticeKind, TargetName};
use discussion_domain::{Target, TargetKind};
use identity_domain::value_objects::AccountId;
use identity_domain::{Account, AccountRepository};
use identity_infrastructure::delivery::LinkDelivery;
use identity_infrastructure::postgres::PgAccountRepository;
use sk_document::{Document, FigureCheck, FigureProblem};
use sk_kernel::{Language, QueryHandler, RepositoryError};
use uuid::Uuid;

use super::figures::SiteFigures;
use super::state::Feedbacks;
use crate::app::routes::{Detail, Page, through_sign_in};
use crate::features::blog::Form;
use crate::i18n::{Locale, td_string};

/// What is commented, as the context that publishes it knows it.
enum Named {
    Unknown,
    Unpublished,
    Published(TargetName),
}

/// [`DiscussionHost`] over the identity, blog and client contexts.
#[derive(Debug, Clone)]
pub(crate) struct SiteDiscussions {
    accounts: Arc<PgAccountRepository>,
    blog: Arc<BlogQueryHandler<PgBlogRepository>>,
    testimonials: Arc<Feedbacks>,
    mail: Arc<LinkDelivery>,
}

impl SiteDiscussions {
    pub(crate) fn new(
        accounts: Arc<PgAccountRepository>,
        blog: Arc<BlogQueryHandler<PgBlogRepository>>,
        testimonials: Arc<Feedbacks>,
        mail: Arc<LinkDelivery>,
    ) -> Self {
        Self {
            accounts,
            blog,
            testimonials,
            mail,
        }
    }

    async fn named(&self, target: Target, language: Language) -> Result<Named, RepositoryError> {
        match target.kind {
            TargetKind::Article => self.writing(target.id, language).await,
            TargetKind::Testimonial => self.testimonial(target.id, language).await,
        }
    }

    async fn writing(&self, id: Uuid, language: Language) -> Result<Named, RepositoryError> {
        let named = self
            .blog
            .handle(NameWriting { id, language })
            .await
            .map_err(RepositoryError::storage)?;
        Ok(match named {
            WritingName::Unknown => Named::Unknown,
            WritingName::Unpublished => Named::Unpublished,
            WritingName::Published {
                form,
                language,
                slug,
                title,
            } => Named::Published(TargetName {
                title,
                address: Form::from(form)
                    .detail()
                    .path(language.into(), &slug.to_string()),
            }),
        })
    }

    async fn testimonial(&self, id: Uuid, language: Language) -> Result<Named, RepositoryError> {
        let named = self
            .testimonials
            .handle(NameFeedback { id })
            .await
            .map_err(RepositoryError::storage)?;
        let locale = Locale::from(language);
        Ok(match named {
            FeedbackName::Unknown => Named::Unknown,
            FeedbackName::Unpublished => Named::Unpublished,
            FeedbackName::Published(name) => Named::Published(TargetName {
                title: td_string!(locale, testimonials.of, name = name).to_string(),
                address: Detail::Testimonial.path(locale, &id.to_string()),
            }),
        })
    }

    /// Writes and sends the email of a notice.
    async fn send(&self, notice: &Notice) -> Result<(), RepositoryError> {
        let reader = match notice.kind {
            NoticeKind::Waiting | NoticeKind::Reported(_) => self.accounts.find_owner().await?,
            NoticeKind::Answered { to } => self.accounts.find(AccountId::from_uuid(to)).await?,
        };

        // An account gone meanwhile has nobody left to tell.
        let Some(reader) = reader else {
            return Ok(());
        };

        let Some(target) = self.published(notice.target, reader.language()).await? else {
            return Ok(());
        };

        let (subject, body) = told(notice, &reader, &target, self.mail.origin());
        self.mail
            .send_message(reader.profile().email.as_str(), subject, body)
            .await
            .map_err(RepositoryError::storage)
    }
}

impl FigureCheck for SiteDiscussions {
    fn check(&self, document: &Document) -> Result<(), FigureProblem> {
        SiteFigures.check(document)
    }
}

impl DiscussionHost for SiteDiscussions {
    async fn name_of(&self, account: Uuid) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .accounts
            .find(AccountId::from_uuid(account))
            .await?
            .map(|account| account.shown_name()))
    }

    async fn published(
        &self,
        target: Target,
        language: Language,
    ) -> Result<Option<TargetName>, RepositoryError> {
        Ok(match self.named(target, language).await? {
            Named::Published(target) => Some(target),
            Named::Unknown | Named::Unpublished => None,
        })
    }

    async fn exists(&self, target: Target) -> Result<bool, RepositoryError> {
        // The language changes nothing to whether it is there.
        let named = self.named(target, Language::French).await?;
        Ok(!matches!(named, Named::Unknown))
    }

    fn tell(&self, notice: Notice) {
        let site = self.clone();
        tokio::spawn(async move {
            if let Err(error) = site.send(&notice).await {
                tracing::error!(%error, "nobody was told of a comment: the email did not leave");
            }
        });
    }
}

/// The email about a comment, in its reader's language.
fn told(notice: &Notice, reader: &Account, target: &TargetName, origin: &str) -> (String, String) {
    let locale = Locale::from(reader.language());
    let title = target.title.as_str();
    let text = notice.text.as_str();
    let name = notice
        .by
        .clone()
        .unwrap_or_else(|| td_string!(locale, discussion.former).to_owned());
    let judged = |filter: &str| {
        let list = format!("{}?filter={filter}", Page::AdminComments.path(locale));
        format!("{origin}{}", through_sign_in(locale, &list))
    };

    match &notice.kind {
        NoticeKind::Waiting => (
            td_string!(locale, discussion.mail.waiting_subject, name = &name).to_string(),
            td_string!(
                locale,
                discussion.mail.waiting_body,
                name = &name,
                title = title,
                text = text,
                url = judged("waiting")
            )
            .to_string(),
        ),
        NoticeKind::Reported(reason) => {
            let reason = if reason.is_empty() {
                td_string!(locale, discussion.mail.no_reason)
            } else {
                reason
            };

            (
                td_string!(locale, discussion.mail.reported_subject, title = title).to_string(),
                td_string!(
                    locale,
                    discussion.mail.reported_body,
                    name = &name,
                    text = text,
                    reason = reason,
                    url = judged("reported")
                )
                .to_string(),
            )
        }
        NoticeKind::Answered { .. } => (
            td_string!(
                locale,
                discussion.mail.answered_subject,
                name = &name,
                title = title
            )
            .to_string(),
            td_string!(
                locale,
                discussion.mail.answered_body,
                reader = reader.shown_name(),
                name = &name,
                text = text,
                url = format!("{origin}{}#comment-{}", target.address, notice.comment),
                choices = format!("{origin}{}", Page::Account.path(locale))
            )
            .to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use discussion_domain::CommentId;
    use identity_domain::value_objects::{Email, PersonName};

    use super::*;

    fn write(kind: NoticeKind) -> (String, String) {
        let reader = Account::register_member(
            PersonName::new("Ada", "Lovelace").expect("a name"),
            Email::parse("ada@example.com").expect("an email"),
            Language::English,
        );
        let notice = Notice {
            kind,
            comment: CommentId::from_uuid(Uuid::nil()),
            target: Target {
                kind: TargetKind::Article,
                id: Uuid::nil(),
            },
            by: Some("Grace".to_owned()),
            text: "Is <T> needed?".to_owned(),
        };
        let target = TargetName {
            title: "The cache".to_owned(),
            address: "/en/articles/the-cache".to_owned(),
        };
        told(&notice, &reader, &target, "https://example.com")
    }

    #[test]
    fn the_owner_is_led_to_what_waits_for_them() {
        let (subject, body) = write(NoticeKind::Waiting);
        assert!(subject.contains("Grace"));
        assert!(body.contains("Is <T> needed?"), "{body}");
        assert!(
            body.contains("https://example.com/en/sign-in?next=/en/admin/comments?filter=waiting")
        );

        let (_, body) = write(NoticeKind::Reported(String::new()));
        assert!(body.contains("not given") && body.contains("filter=reported"));
    }

    #[test]
    fn an_answer_leads_to_its_place_and_never_to_the_workshop() {
        let (subject, body) = write(NoticeKind::Answered { to: Uuid::nil() });

        assert!(subject.contains("Grace") && subject.contains("The cache"));
        assert!(body.contains("/en/articles/the-cache#comment-00000000"));
        assert!(body.contains("https://example.com/en/account"));
        assert!(!body.contains("admin"));
    }
}
