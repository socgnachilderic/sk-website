use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// An international phone number, written `+<dial code> <number>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhoneNumber {
    dial_code: u16,
    number: String,
}

impl PhoneNumber {
    pub fn dial_code(&self) -> u16 {
        self.dial_code
    }

    /// The subscriber number, digits only.
    pub fn number(&self) -> &str {
        &self.number
    }

    /// A number as typed by someone from `region` (`CM`, an ISO 3166-1
    /// alpha-2 code), in their country's own way or with its dial code,
    /// checked against that country's numbering plan.
    ///
    /// # Errors
    ///
    /// [`ValidationError::InvalidPhoneNumber`] when the region is unknown or
    /// the number cannot be dialled there.
    pub fn in_region(region: &str, typed: &str) -> Result<Self, ValidationError> {
        let invalid = || ValidationError::InvalidPhoneNumber {
            value: typed.to_owned(),
        };
        let id = region_id(region).ok_or_else(invalid)?;
        let parsed = phonenumber::parse(Some(id), typed).map_err(|_| invalid())?;

        if !parsed.is_valid() || parsed.country().id() != Some(id) {
            return Err(invalid());
        }

        Ok(Self {
            dial_code: parsed.code().value(),
            number: parsed.national().value().to_string(),
        })
    }

    /// A mobile number of `region`, written its national way: `6 71 23 45 67`
    /// in Cameroon. It shows people the shape of the number asked for.
    pub fn example(region: &str) -> Option<String> {
        example(region)
    }

    /// A number typed so far, laid out the way `region` writes its numbers,
    /// digit by digit, so that it can be shown while it is being typed:
    /// `69000` becomes `6 90 00` in Cameroon. Digits beyond the usual length
    /// follow as typed.
    pub fn as_typed(region: &str, typed: &str) -> String {
        let digits: Vec<char> = typed.chars().filter(char::is_ascii_digit).collect();

        let Some(layout) = example(region) else {
            return digits.into_iter().collect();
        };

        let mut shown = String::new();
        let mut next = digits.iter();
        let mut pending_separator = String::new();

        for slot in layout.chars() {
            if slot.is_ascii_digit() {
                let Some(digit) = next.next() else {
                    return shown;
                };

                shown.push_str(&pending_separator);
                pending_separator.clear();
                shown.push(*digit);
            } else {
                pending_separator.push(slot);
            }
        }

        shown.extend(next);
        shown
    }
}

/// The phonenumber crate's identifier of a region, from its alpha-2 code.
fn region_id(region: &str) -> Option<phonenumber::country::Id> {
    region.trim().to_ascii_uppercase().parse().ok()
}

/// See [`PhoneNumber::example`].
fn example(region: &str) -> Option<String> {
    let id = region_id(region)?;
    let metadata = phonenumber::metadata::DATABASE.by_id(id.as_ref())?;
    let descriptors = metadata.descriptors();
    let sample = descriptors
        .mobile()
        .and_then(|mobile| mobile.example())
        .or_else(|| descriptors.general().example())?;
    let parsed = phonenumber::parse(Some(id), sample).ok()?;
    Some(
        parsed
            .format()
            .mode(phonenumber::Mode::National)
            .to_string(),
    )
}

impl FromStr for PhoneNumber {
    type Err = ValidationError;

    /// Accepts `+237 690000000`, `237 690 00 00 00` and similar: the first
    /// group is the dial code, the remaining groups form the number.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || ValidationError::InvalidPhoneNumber {
            value: value.to_owned(),
        };

        let mut groups = value.split_whitespace();
        let dial_code = groups
            .next()
            .map(|code| code.strip_prefix('+').unwrap_or(code))
            .filter(|code| !code.is_empty() && code.chars().all(|c| c.is_ascii_digit()))
            .and_then(|code| code.parse::<u16>().ok())
            .ok_or_else(invalid)?;
        let number: String = groups.collect();

        if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
            return Err(invalid());
        }

        Ok(Self { dial_code, number })
    }
}

impl fmt::Display for PhoneNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "+{} {}", self.dial_code, self.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dial_code_and_number() {
        let phone: PhoneNumber = "+237 690 00 00 00".parse().expect("valid phone number");

        assert_eq!(phone.dial_code(), 237);
        assert_eq!(phone.number(), "690000000");
        assert_eq!(phone.to_string(), "+237 690000000");
    }

    #[test]
    fn accepts_a_dial_code_without_plus_sign() {
        let phone: PhoneNumber = "237 690000000".parse().expect("valid phone number");

        assert_eq!(phone.to_string(), "+237 690000000");
    }

    #[test]
    fn a_number_follows_its_countrys_numbering_plan() {
        let phone = PhoneNumber::in_region("cm", "6 90 00 00 00").expect("a Cameroonian mobile");
        assert_eq!(phone.to_string(), "+237 690000000");
        let french = PhoneNumber::in_region("FR", "06 12 34 56 78").expect("a French mobile");
        assert_eq!(french.to_string(), "+33 612345678");
        assert!(PhoneNumber::in_region("CM", "+33 6 12 34 56 78").is_err());
        assert!(PhoneNumber::in_region("CM", "123").is_err());
        assert!(PhoneNumber::in_region("ZZ", "690000000").is_err());
    }

    #[test]
    fn a_number_is_laid_out_while_it_is_typed() {
        assert_eq!(PhoneNumber::example("CM").as_deref(), Some("6 71 23 45 67"));
        assert_eq!(PhoneNumber::as_typed("CM", "69000"), "6 90 00");
        assert_eq!(PhoneNumber::as_typed("CM", "6 9-0"), "6 90");
        assert_eq!(PhoneNumber::as_typed("CM", "6900000001"), "6 90 00 00 001");
        assert_eq!(PhoneNumber::as_typed("FR", "0612"), "06 12");
        assert_eq!(PhoneNumber::as_typed("CM", ""), "");
    }

    #[test]
    fn rejects_malformed_numbers() {
        for value in ["", "+237", "690000000", "+abc 690000000", "+237 69O000000"] {
            assert!(
                value.parse::<PhoneNumber>().is_err(),
                "`{value}` should be rejected"
            );
        }
    }
}
