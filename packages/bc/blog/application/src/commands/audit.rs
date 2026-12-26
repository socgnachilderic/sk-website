//! What each change to the blog writes in the journal.

use blog_domain::{Language, Slug};
use sk_kernel::{Actor, AuditNote, Audited, Subject};
use uuid::Uuid;

use super::{
    ArchiveArticle, CreateArticle, DeleteArticle, EmptyTrash, FeatureArticle, FileArticle,
    NameTopic, PublishVersion, PurgeTrash, RemoveTopic, RestoreArticle, TrashArticle,
    UnarchiveArticle, UnpublishVersion, WriteDraft, Written,
};

/// The kinds of things the blog's lines are about.
const ARTICLE: &str = "article";
const TOPIC: &str = "topic";
/// The line of the trash emptied at once.
const TRASH: &str = "trash";

fn article(actor: &Actor, action: &'static str, id: Uuid) -> AuditNote {
    AuditNote::new(actor, action, Subject::new(ARTICLE, &id))
}

/// Names the line after the title the change answered.
fn titled(note: &mut AuditNote, title: &String) {
    note.label.clone_from(title);
}

/// Names the line after the titles of the articles deleted together.
fn listed(note: &mut AuditNote, titles: &[String]) {
    note.label = titles.join(" · ");
}

impl Audited<Uuid> for CreateArticle {
    fn audit(&self) -> AuditNote {
        article(&self.actor, "created", Uuid::nil()).labelled(&self.title)
    }

    fn complete(note: &mut AuditNote, id: &Uuid) {
        note.subject.id = id.to_string();
    }
}

impl Audited<Written> for WriteDraft {
    fn audit(&self) -> AuditNote {
        article(&self.actor, "written", self.id)
            .labelled(language_title(&self.title, self.language))
    }
}

/// The title, said in which language it was written.
fn language_title(title: &str, language: Language) -> String {
    format!("{title} ({})", language.code())
}

impl Audited<String> for PublishVersion {
    fn audit(&self) -> AuditNote {
        // The language waits in the label for the title.
        article(&self.actor, "published", self.id).labelled(self.language.code())
    }

    fn complete(note: &mut AuditNote, title: &String) {
        note.label = format!("{title} ({})", note.label);
    }
}

impl Audited<String> for UnpublishVersion {
    fn audit(&self) -> AuditNote {
        article(&self.actor, "unpublished", self.id).labelled(self.language.code())
    }

    fn complete(note: &mut AuditNote, title: &String) {
        note.label = format!("{title} ({})", note.label);
    }
}

impl Audited<String> for FileArticle {
    fn audit(&self) -> AuditNote {
        article(&self.actor, "filed", self.id)
    }

    fn complete(note: &mut AuditNote, title: &String) {
        titled(note, title);
    }
}

impl Audited<String> for FeatureArticle {
    fn audit(&self) -> AuditNote {
        let action = if self.featured {
            "featured"
        } else {
            "unfeatured"
        };

        article(&self.actor, action, self.id)
    }

    fn complete(note: &mut AuditNote, title: &String) {
        titled(note, title);
    }
}

macro_rules! shelved {
    ($($command:ident => $action:literal),* $(,)?) => {$(
        impl Audited<String> for $command {
            fn audit(&self) -> AuditNote {
                article(&self.actor, $action, self.id)
            }

            fn complete(note: &mut AuditNote, title: &String) {
                titled(note, title);
            }
        }
    )*};
}

shelved! {
    ArchiveArticle => "archived",
    UnarchiveArticle => "unarchived",
    TrashArticle => "trashed",
    RestoreArticle => "restored",
    DeleteArticle => "deleted",
}

impl Audited<Vec<String>> for EmptyTrash {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "emptied", Subject::new(ARTICLE, TRASH))
    }

    fn complete(note: &mut AuditNote, titles: &Vec<String>) {
        listed(note, titles);
    }

    fn changed_nothing(titles: &Vec<String>) -> bool {
        titles.is_empty()
    }
}

impl Audited<Vec<String>> for PurgeTrash {
    fn audit(&self) -> AuditNote {
        // The site deletes on time, as nobody in particular.
        AuditNote::new(&Actor::Visitor, "purged", Subject::new(ARTICLE, TRASH))
    }

    fn complete(note: &mut AuditNote, titles: &Vec<String>) {
        listed(note, titles);
    }

    fn changed_nothing(titles: &Vec<String>) -> bool {
        titles.is_empty()
    }
}

impl Audited<Slug> for NameTopic {
    fn audit(&self) -> AuditNote {
        let action = if self.slug.is_some() {
            "renamed"
        } else {
            "created"
        };

        let name = self
            .names
            .iter()
            .find(|(language, _)| *language == Language::French)
            .map(|(_, name)| name.as_str())
            .unwrap_or_default();
        AuditNote::new(
            &self.actor,
            action,
            Subject::new(
                TOPIC,
                &self
                    .slug
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
            ),
        )
        .labelled(name)
    }

    fn complete(note: &mut AuditNote, slug: &Slug) {
        note.subject.id = slug.to_string();
    }
}

impl Audited<String> for RemoveTopic {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "removed", Subject::new(TOPIC, &self.slug))
    }

    fn complete(note: &mut AuditNote, name: &String) {
        titled(note, name);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use sk_kernel::{CommandHandler, MemoryTrail, Recorded};

    use super::*;
    use crate::commands::BlogCommandHandler;
    use crate::testing::{blog, owner, slug};

    #[tokio::test]
    async fn the_journal_names_what_went_to_the_trash_and_what_left_it() {
        let blog = blog().await;
        let trail = Arc::new(MemoryTrail::default());
        let handler = Recorded::new(
            BlogCommandHandler::new(blog.clone(), Arc::new(sk_document::Unchecked)),
            trail.clone(),
        );
        let id = blog_domain::ArticleRepository::find_by_slug(
            blog.as_ref(),
            Language::French,
            &slug("le-cache"),
        )
        .await
        .expect("read")
        .expect("found")
        .id();

        handler
            .handle(TrashArticle { actor: owner(), id })
            .await
            .expect("trashed");
        handler
            .handle(EmptyTrash {
                actor: owner(),
                form: blog_domain::Form::Article,
            })
            .await
            .expect("emptied");

        let lines: Vec<_> = trail
            .notes()
            .into_iter()
            .map(|note| {
                (
                    note.action,
                    note.subject.id,
                    note.label,
                    note.actor.is_some(),
                )
            })
            .collect();
        assert_eq!(
            lines,
            [
                ("trashed", id.to_string(), "Le cache".to_owned(), true),
                ("emptied", TRASH.to_owned(), "Le cache".to_owned(), true),
            ]
        );
    }
}
