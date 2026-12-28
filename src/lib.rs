#![forbid(unsafe_code)]
use url::Url;
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Limit,
    Origin,
}
pub struct Endpoint {
    base: Url,
}
fn validate(s: &str) -> Result<Url, Error> {
    if s.len() > 4096 {
        return Err(Error::Limit);
    }
    if !s.starts_with("https://")
        || s.chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return Err(Error::Invalid);
    }
    let authority = s[8..].split(['/', '?', '#']).next().ok_or(Error::Invalid)?;
    if authority.is_empty() || authority.contains('@') {
        return Err(Error::Invalid);
    }
    let u = Url::parse(s).map_err(|_| Error::Invalid)?;
    if u.fragment().is_some() || u.host().is_none() || u.as_str().len() > 4096 {
        return Err(Error::Invalid);
    }
    Ok(u)
}
impl Endpoint {
    pub fn new(trusted: &str) -> Result<Self, Error> {
        let base = validate(trusted)?;
        if base.path() != "/" || base.query().is_some() {
            return Err(Error::Invalid);
        }
        Ok(Self { base })
    }
    pub fn check(&self, s: &str) -> Result<Url, Error> {
        let url = validate(s)?;
        if url.host() != self.base.host() || url.port() != self.base.port() {
            return Err(Error::Origin);
        }
        Ok(url)
    }
}
#[test]
fn enforce() {
    let ep = Endpoint::new("https://example.org").unwrap();
    assert!(ep.check("https://EXAMPLE.org:443/test").is_ok());
    for input in [
        "http://example.org",
        "https://example.org:8443",
        "https://other.org",
        "https://user@example.org",
        "https://example.org/#test",
        "blob:https://example.org",
    ] {
        assert!(ep.check(input).is_err())
    }
}
