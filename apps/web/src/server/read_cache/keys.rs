//! The questions the public pages ask that may be answered from memory
//! ([`super`]), with what each answer depends on. A filtered answer
//! is keyed by the reader's audience ([`Visibility::widest_for`]), never by
//! the reader.

use blog_application::queries::{FeaturedArticles, GetArticle, ListArticles};
use client_application::{GetTestimonial, ListTestimonials};
use identity_application::queries::GetOwnerProfile;
use portfolio_application::queries::{GetCaseStudy, GetTechnology, ListCaseStudies};
use resume_application::catalogue::{GetProfile, GetResume};
use site_application::queries::{
    GetCopy, GetJourneyQuotes, GetNotablePosts, GetPage, GetReadingNotebook, PublishedPages,
};
use sk_kernel::{ContentTopic, Visibility};

use super::Cacheable;

impl Cacheable for ListCaseStudies {
    const TOPIC: ContentTopic = ContentTopic::Portfolio;

    fn key(&self) -> String {
        format!(
            "{}/{}/{}/{}",
            Visibility::widest_for(&self.actor),
            self.language.code(),
            self.technology.as_ref().map_or("", |slug| slug.as_str()),
            self.kind.map_or("", |kind| kind.code()),
        )
    }
}

impl Cacheable for ListArticles {
    const TOPIC: ContentTopic = ContentTopic::Blog;

    fn key(&self) -> String {
        format!(
            "{}s/{}/{}/{}",
            self.form,
            Visibility::widest_for(&self.actor),
            self.language.code(),
            self.topic.as_ref().map_or("", |slug| slug.as_str()),
        )
    }
}

impl Cacheable for GetArticle {
    const TOPIC: ContentTopic = ContentTopic::Blog;

    fn key(&self) -> String {
        format!(
            "{}/{}/{}/{}",
            self.form,
            Visibility::widest_for(&self.actor),
            self.language.code(),
            self.slug.as_str()
        )
    }
}

impl Cacheable for FeaturedArticles {
    const TOPIC: ContentTopic = ContentTopic::Blog;

    fn key(&self) -> String {
        format!("featured/{}/{}", self.language.code(), self.limit)
    }
}

impl Cacheable for GetCaseStudy {
    const TOPIC: ContentTopic = ContentTopic::Portfolio;

    fn key(&self) -> String {
        format!(
            "{}/{}/{}",
            Visibility::widest_for(&self.actor),
            self.language.code(),
            self.slug.as_str()
        )
    }
}

impl Cacheable for GetTechnology {
    const TOPIC: ContentTopic = ContentTopic::Portfolio;

    fn key(&self) -> String {
        format!(
            "{}/{}/{}",
            Visibility::widest_for(&self.actor),
            self.language.code(),
            self.slug.as_str()
        )
    }
}

impl Cacheable for GetResume {
    const TOPIC: ContentTopic = ContentTopic::Resume;

    fn key(&self) -> String {
        format!(
            "{}/{}",
            self.language.code(),
            self.angle.as_ref().map_or("", |angle| angle.as_str())
        )
    }
}

impl Cacheable for GetProfile {
    const TOPIC: ContentTopic = ContentTopic::Resume;

    fn key(&self) -> String {
        String::new()
    }
}

impl Cacheable for GetOwnerProfile {
    const TOPIC: ContentTopic = ContentTopic::Identity;

    fn key(&self) -> String {
        String::new()
    }
}

impl Cacheable for ListTestimonials {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        "testimonials".to_owned()
    }
}

impl Cacheable for GetTestimonial {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        format!("testimonial/{}", self.id)
    }
}

impl Cacheable for GetJourneyQuotes {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        self.language.code().to_owned()
    }
}

impl Cacheable for GetReadingNotebook {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        self.language.code().to_owned()
    }
}

impl Cacheable for GetNotablePosts {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        self.language.code().to_owned()
    }
}

impl Cacheable for GetCopy {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        String::new()
    }
}

impl Cacheable for GetPage {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        format!("page/{}/{}", self.name, self.language.code())
    }
}

impl Cacheable for PublishedPages {
    const TOPIC: ContentTopic = ContentTopic::Site;

    fn key(&self) -> String {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::{Actor, Grant, Language};

    use super::*;

    fn list(actor: Actor) -> ListCaseStudies {
        ListCaseStudies {
            actor,
            language: Language::French,
            technology: None,
            kind: None,
        }
    }

    fn account(id: u128, grants: &[Grant]) -> Actor {
        Actor::Account {
            id: uuid::Uuid::from_u128(id),
            grants: grants.to_vec(),
        }
    }

    #[test]
    fn an_answer_is_shared_by_an_audience_never_across_audiences() {
        let visitor = list(Actor::Visitor).key();
        let client = list(account(1, &[])).key();
        let first = list(account(2, &[Grant::Recruiter])).key();
        let second = list(account(3, &[Grant::Recruiter])).key();
        let owner = list(account(4, &[Grant::Owner])).key();

        assert_eq!(visitor, client);
        assert_eq!(first, second);
        assert_ne!(visitor, first);
        assert_ne!(first, owner);
    }
}
