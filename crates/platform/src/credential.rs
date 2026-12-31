//! The one secret the application keeps, in the Windows Credential Manager.

use keyring::{Entry, Error, Result};

const SERVICE: &str = "br.frestaintelligence.windows";

fn entry(name: &str) -> Result<Entry> {
    Entry::new(SERVICE, name)
}

pub fn read(name: &str) -> Result<Option<String>> {
    match entry(name)?.get_password() {
        Ok(secret) => Ok(Some(secret)),
        Err(Error::NoEntry) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn save(name: &str, secret: &str) -> Result<()> {
    entry(name)?.set_password(secret)
}

/// Succeeds when there is nothing to remove.
pub fn remove(name: &str) -> Result<()> {
    match entry(name)?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_and_forgets_a_secret() {
        let name = format!("teste-{}", std::process::id());
        assert_eq!(super::read(&name).unwrap(), None);
        super::save(&name, "valor").unwrap();
        let kept = super::read(&name);
        super::remove(&name).unwrap();
        assert_eq!(kept.unwrap().as_deref(), Some("valor"));
        assert_eq!(super::read(&name).unwrap(), None);
        super::remove(&name).unwrap();
    }
}
