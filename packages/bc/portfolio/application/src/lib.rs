//! Portfolio bounded context — application layer.
//!
//! Use cases orchestrating the domain through the [`PortfolioRepository`]
//! port. They return plain DTOs; the body of a case study travels as its
//! [`Document`], a value the presentation layer renders.
//!
//! [`PortfolioRepository`]: portfolio_domain::PortfolioRepository
//! [`Document`]: portfolio_domain::Document

mod agreements;
pub mod commands;
mod dto;
mod error;
pub mod queries;
#[cfg(test)]
mod testing;

pub use agreements::{Agreed, ClientAgreements};
pub use dto::{
    CaseStudyDto, CaseStudyLine, CaseStudyList, CaseStudySummary, EditableCaseStudy, FacetDto,
    FigureDto, TechnologyDto, TechnologyPage,
};
pub use error::PortfolioError;
