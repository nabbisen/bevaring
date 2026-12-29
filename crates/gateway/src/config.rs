//! The configuration of the Worker, read once per request and validated.

use core::fmt;

use bevaring_core::id::UserId;

#[cfg(test)]
mod tests;

/// The name of the variable that names the environment.
pub const ENVIRONMENT_VARIABLE: &str = "BEVARING_ENVIRONMENT";

/// The name of the variable that names the user of development sign-in.
/// It is accepted in the local environment only.
pub const DEVELOPMENT_USER_VARIABLE: &str = "BEVARING_DEV_USER";

/// The name of the variable that holds the key of development sign-in.
/// It is accepted in the local environment only.
pub const DEVELOPMENT_KEY_VARIABLE: &str = "BEVARING_DEV_KEY";

/// The name of the D1 binding.
pub const DATABASE_BINDING: &str = "DB";

/// Where the Worker runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// A developer's machine or a continuous-integration job, under the
    /// local runtime.
    Local,
    /// The hosted environment for rehearsal.
    Staging,
    /// The hosted environment that serves customers.
    Production,
}

impl Environment {
    /// The name of the environment, as it is configured.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        [Self::Local, Self::Staging, Self::Production]
            .into_iter()
            .find(|environment| environment.name() == name)
    }
}

/// The value of a configuration variable, as the runtime holds it.
#[derive(Clone, PartialEq, Eq)]
pub enum Setting {
    /// The variable is not set.
    Unset,
    /// The variable holds this text. An empty text counts as not set.
    Text(String),
    /// The variable holds something that is not text, such as a number or
    /// a list.
    NotText,
}

impl Setting {
    /// The text of the variable, or `None` when it is not set.
    fn text(&self, variable: &'static str) -> Result<Option<&str>, ConfigError> {
        match self {
            Self::Unset => Ok(None),
            Self::Text(text) => Ok(Some(text.as_str()).filter(|text| !text.is_empty())),
            Self::NotText => Err(ConfigError::NotText { variable }),
        }
    }
}

impl fmt::Debug for Setting {
    /// Says which kind of value it is and never the value: a variable can
    /// hold a secret.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unset => "Unset",
            Self::Text(_) => "Text(..)",
            Self::NotText => "NotText",
        })
    }
}

/// Why the configuration is not usable. A Worker with an unusable
/// configuration serves nothing: there is no default to fall back to.
///
/// A message names the variable and never its value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// The environment is not named.
    #[error("the variable BEVARING_ENVIRONMENT is not set")]
    EnvironmentMissing,
    /// The environment has a name that is not known.
    #[error("the variable BEVARING_ENVIRONMENT does not name a known environment")]
    EnvironmentUnknown,
    /// A variable holds something that is not text.
    #[error("the variable {variable} does not hold a text")]
    NotText {
        /// The name of the variable.
        variable: &'static str,
    },
    /// Development sign-in is configured outside the local environment.
    #[error(
        "the variables BEVARING_DEV_USER and BEVARING_DEV_KEY are set outside the local environment"
    )]
    DevelopmentSignInOutsideLocal,
    /// Only one of the two variables of development sign-in is set.
    #[error("development sign-in needs both BEVARING_DEV_USER and BEVARING_DEV_KEY")]
    DevelopmentSignInIncomplete,
    /// The development user is not a canonical identifier.
    #[error("the variable BEVARING_DEV_USER is not a canonical UUID")]
    DevelopmentUserInvalid,
    /// The development key is too short, too long, or holds a character
    /// that a key does not have.
    #[error(
        "the variable BEVARING_DEV_KEY is not a key: 32 to 128 letters, digits, hyphens or underscores"
    )]
    DevelopmentKeyInvalid,
    /// The database is not bound.
    #[error("the database binding DB is missing")]
    DatabaseMissing,
}

/// The key of development sign-in: a secret that the tool which starts the
/// local server makes for that one run.
///
/// It is what proves that a request comes from the developer's own
/// browser. Nothing else about a request can: under the local runtime a
/// client can choose the address and the host a Worker sees.
#[derive(Clone)]
pub struct DevelopmentKey(String);

impl DevelopmentKey {
    /// The shortest key, in characters.
    pub const MIN_LENGTH: usize = 32;
    /// The longest key, in characters.
    pub const MAX_LENGTH: usize = 128;

    /// A key is ASCII letters, digits, hyphens and underscores, so that it
    /// can be written into an address and into a cookie as it is.
    fn parse(text: &str) -> Option<Self> {
        let well_formed = (Self::MIN_LENGTH..=Self::MAX_LENGTH).contains(&text.len())
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        well_formed.then(|| Self(text.to_owned()))
    }

    /// Whether a presented text is the key.
    ///
    /// Every character is compared, whatever the earlier ones were, so the
    /// time the comparison takes says nothing about how much of a guess
    /// was right.
    #[must_use]
    pub fn matches(&self, presented: &str) -> bool {
        let key = self.0.as_bytes();
        let presented = presented.as_bytes();
        key.len() == presented.len()
            && key
                .iter()
                .zip(presented)
                .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
                == 0
    }

    /// The key as text, for the cookie that carries it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl PartialEq for DevelopmentKey {
    fn eq(&self, other: &Self) -> bool {
        self.matches(&other.0)
    }
}

impl Eq for DevelopmentKey {}

impl fmt::Debug for DevelopmentKey {
    /// Never shows the key.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DevelopmentKey(..)")
    }
}

/// What development sign-in needs: who is signed in, and the key that a
/// request must present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevelopmentSignIn {
    user: UserId,
    key: DevelopmentKey,
}

impl DevelopmentSignIn {
    /// The user that development sign-in signs in.
    #[must_use]
    pub const fn user(&self) -> UserId {
        self.user
    }

    /// The key a request must present.
    #[must_use]
    pub const fn key(&self) -> &DevelopmentKey {
        &self.key
    }
}

/// A validated configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    environment: Environment,
    development: Option<DevelopmentSignIn>,
}

impl Config {
    /// Validates the configuration variables.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when
    ///
    /// - a variable holds something that is not text;
    /// - the environment is missing or unknown;
    /// - a variable of development sign-in is set outside the local
    ///   environment;
    /// - only one of the two variables of development sign-in is set; or
    /// - the development user or the development key is not well formed.
    pub fn from_settings(
        environment: &Setting,
        development_user: &Setting,
        development_key: &Setting,
    ) -> Result<Self, ConfigError> {
        let environment = match environment.text(ENVIRONMENT_VARIABLE)? {
            None => return Err(ConfigError::EnvironmentMissing),
            Some(name) => Environment::from_name(name).ok_or(ConfigError::EnvironmentUnknown)?,
        };
        let user = development_user.text(DEVELOPMENT_USER_VARIABLE)?;
        let key = development_key.text(DEVELOPMENT_KEY_VARIABLE)?;
        let development = match (user, key) {
            (None, None) => None,
            _ if environment != Environment::Local => {
                return Err(ConfigError::DevelopmentSignInOutsideLocal);
            }
            (Some(user), Some(key)) => Some(DevelopmentSignIn {
                user: user
                    .parse()
                    .map_err(|_| ConfigError::DevelopmentUserInvalid)?,
                key: DevelopmentKey::parse(key).ok_or(ConfigError::DevelopmentKeyInvalid)?,
            }),
            _ => return Err(ConfigError::DevelopmentSignInIncomplete),
        };
        Ok(Self {
            environment,
            development,
        })
    }

    /// Where the Worker runs.
    #[must_use]
    pub const fn environment(&self) -> Environment {
        self.environment
    }

    /// Development sign-in, when it is configured. It is `None` outside the
    /// local environment, whatever was configured.
    #[must_use]
    pub fn development_sign_in(&self) -> Option<&DevelopmentSignIn> {
        self.development
            .as_ref()
            .filter(|_| self.environment == Environment::Local)
    }
}
