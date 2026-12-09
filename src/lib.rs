//! SigmaOS activemq component
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use thiserror::Error;

/// Error types for this component.
#[derive(Debug, Error)]
pub enum ComponentError {
    /// Not initialised.
    #[error("component not initialised")]
    NotInitialised,
    /// Unsupported operation.
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// Component handle.
#[derive(Debug, Default, Clone)]
pub struct Component {
    initialised: bool,
}

impl Component {
    /// Create uninitialised component.
    pub fn new() -> Self {
        Self::default()
    }
    /// Initialise.
    pub fn init(&mut self) -> ComponentResult<()> {
        self.initialised = true;
        Ok(())
    }
    /// Is ready?
    pub fn is_ready(&self) -> bool {
        self.initialised
    }
    /// Run.
    pub fn run(&self) -> ComponentResult<()> {
        if !self.initialised {
            return Err(ComponentError::NotInitialised);
        }
        Ok(())
    }
    /// Reset.
    pub fn reset(&mut self) {
        self.initialised = false;
    }
}

// ---------- ActiveMQ broker audit ----------

/// Transport connector spec parsed from activemq.xml.
#[derive(Debug, Clone, PartialEq)]
pub struct Connector {
    /// Connector name attribute.
    pub name: String,
    /// Full URI.
    pub uri: String,
    /// Port parsed from URI (0 if none).
    pub port: u16,
    /// Scheme before `://`.
    pub transport: String,
}

/// Parse `<transportConnector name="..." uri="..."/>` entries.
pub fn parse_connectors(xml: &str) -> Vec<Connector> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<transportConnector") {
        // skip the plural wrapper <transportConnectors>
        let after = pos + "<transportConnector".len();
        if rest[after..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        {
            rest = &rest[after..];
            continue;
        }
        rest = &rest[pos + 1..];
        let end = rest.find('>').unwrap_or(rest.len());
        let tag = &rest[..end];
        let name = attr(tag, "name").unwrap_or_default();
        let uri = attr(tag, "uri").unwrap_or_default();
        let transport = uri.split("://").next().unwrap_or("").to_string();
        let port = uri
            .rsplit(':')
            .next()
            .and_then(|p| {
                p.trim_end_matches(|c: char| !c.is_ascii_digit())
                    .parse()
                    .ok()
            })
            .unwrap_or(0);
        out.push(Connector {
            name,
            uri,
            port,
            transport,
        });
        rest = &rest[end..];
    }
    out
}

fn attr(tag: &str, key: &str) -> Option<String> {
    let pat = format!("{key}=\"");
    let start = tag.find(&pat)? + pat.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

/// Broker version from `activemq --version`-ish text or jar name.
pub fn detect_version(text: &str) -> Option<String> {
    for tok in text.split_whitespace() {
        if tok.chars().next().is_some_and(|c| c.is_ascii_digit()) && tok.contains('.') {
            return Some(
                tok.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.')
                    .to_string(),
            );
        }
    }
    None
}

/// Security findings for a connector list.
pub fn security_findings(connectors: &[Connector]) -> Vec<String> {
    let mut out = Vec::new();
    for c in connectors {
        if c.transport == "tcp" && c.uri.contains("0.0.0.0") {
            out.push(format!("{}: open TCP bind 0.0.0.0:{}", c.name, c.port));
        }
        if c.transport == "tcp" && !c.uri.contains("transport.") {
            // no auth params hinted
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_new_not_ready() {
        assert!(!Component::new().is_ready());
    }
    #[test]
    fn test_init_ok() {
        let mut c = Component::new();
        c.init().unwrap();
        assert!(c.is_ready());
    }
    #[test]
    fn test_run_before_init_err() {
        assert!(Component::new().run().is_err());
    }
    #[test]
    fn test_run_after_init_ok() {
        let mut c = Component::new();
        c.init().unwrap();
        assert!(c.run().is_ok());
    }
    #[test]
    fn test_reset() {
        let mut c = Component::new();
        c.init().unwrap();
        c.reset();
        assert!(!c.is_ready());
    }
}

#[cfg(test)]
mod broker_tests {
    use super::*;

    #[test]
    fn parses_connectors() {
        let xml = r#"<broker><transportConnectors>
            <transportConnector name="openwire" uri="tcp://0.0.0.0:61616?maximumConnections=1000"/>
            <transportConnector name="amqp" uri="amqp://localhost:5672"/>
            <transportConnector name="ws" uri="ws://0.0.0.0:61614"/>
        </transportConnectors></broker>"#;
        let cs = parse_connectors(xml);
        assert_eq!(cs.len(), 3);
        assert_eq!(cs[0].transport, "tcp");
        assert_eq!(cs[0].port, 61616);
        assert_eq!(cs[1].port, 5672);
    }

    #[test]
    fn security_flags_open_bind() {
        let cs =
            parse_connectors(r#"<x><transportConnector name="o" uri="tcp://0.0.0.0:61616"/></x>"#);
        assert_eq!(security_findings(&cs).len(), 1);
    }
}
