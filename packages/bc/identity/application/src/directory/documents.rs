//! How a recruiter and a company are filed in the search index.

use identity_domain::Account;
use sk_kernel::{SearchDocument, Visibility, search_key};

/// The index of the recruiters, one document per account.
pub const RECRUITERS: &str = "recruiters";
/// The index of the companies recruiters were invited for, one document
/// per name however it was written.
pub const COMPANIES: &str = "companies";

/// The recruiter, found by name, address or company; and their company,
/// when the invitation named one.
pub(super) fn documents(recruiter: &Account, company: Option<&str>) -> Vec<SearchDocument> {
    let profile = recruiter.profile();
    let company = company.map(str::trim).filter(|company| !company.is_empty());
    let email = profile.email.as_str().to_owned();
    let mut documents = vec![SearchDocument {
        index: RECRUITERS,
        id: recruiter.id().as_uuid().to_string(),
        title: format!("{} {}", profile.name.first_name(), profile.name.last_name()),
        subtitle: Some(
            company.map_or_else(|| email.clone(), |company| format!("{company} · {email}")),
        ),
        terms: std::iter::once(email)
            .chain(company.map(str::to_owned))
            .collect(),
        visibility: Visibility::Private,
    }];

    if let Some(company) = company {
        documents.push(company_document(company));
    }

    documents
}

/// A company, filed under its folded name: « ACME » and « Acme » are one.
pub(super) fn company_document(company: &str) -> SearchDocument {
    SearchDocument {
        index: COMPANIES,
        id: search_key(company),
        title: company.to_owned(),
        subtitle: None,
        terms: Vec::new(),
        visibility: Visibility::Private,
    }
}
