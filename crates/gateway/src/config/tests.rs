use super::*;

const USER: &str = "019b0c5e-0000-7000-8000-000000000001";
const KEY: &str = "k3y-of-one-run_0123456789abcdefABCDEF";

fn text(value: &str) -> Setting {
    Setting::Text(value.to_owned())
}

fn config(environment: &str, user: &Setting, key: &Setting) -> Result<Config, ConfigError> {
    Config::from_settings(&text(environment), user, key)
}

#[test]
fn the_environment_must_be_named_and_known() {
    let unset = Setting::Unset;
    assert_eq!(
        Config::from_settings(&unset, &unset, &unset),
        Err(ConfigError::EnvironmentMissing)
    );
    assert_eq!(
        config("", &unset, &unset),
        Err(ConfigError::EnvironmentMissing)
    );
    for name in ["Local", "LOCAL", "dev", "prod", "local ", "test", "ci"] {
        assert_eq!(
            config(name, &unset, &unset),
            Err(ConfigError::EnvironmentUnknown)
        );
    }
    for environment in [
        Environment::Local,
        Environment::Staging,
        Environment::Production,
    ] {
        let config = config(environment.name(), &unset, &unset).unwrap();
        assert_eq!(config.environment(), environment);
        assert_eq!(config.development_sign_in(), None);
    }
}

#[test]
fn development_sign_in_is_accepted_in_the_local_environment_only() {
    let unset = Setting::Unset;
    let config_local = config("local", &text(USER), &text(KEY)).unwrap();
    let development = config_local.development_sign_in().unwrap();
    assert_eq!(development.user(), USER.parse().unwrap());
    assert!(development.key().matches(KEY));

    for name in ["staging", "production"] {
        for (user, key) in [
            (text(USER), text(KEY)),
            (text(USER), unset.clone()),
            (unset.clone(), text(KEY)),
        ] {
            assert_eq!(
                config(name, &user, &key),
                Err(ConfigError::DevelopmentSignInOutsideLocal),
                "{name}"
            );
        }
        // An empty value counts as not set.
        assert!(config(name, &text(""), &text("")).is_ok());
    }
}

#[test]
fn development_sign_in_needs_the_user_and_the_key() {
    let unset = Setting::Unset;
    assert_eq!(
        config("local", &text(USER), &unset),
        Err(ConfigError::DevelopmentSignInIncomplete)
    );
    assert_eq!(
        config("local", &unset, &text(KEY)),
        Err(ConfigError::DevelopmentSignInIncomplete)
    );
    assert_eq!(
        config("local", &text(USER), &text("")),
        Err(ConfigError::DevelopmentSignInIncomplete)
    );
    // Neither is set: development sign-in is off, and that is no error.
    let off = config("local", &unset, &unset).unwrap();
    assert_eq!(off.development_sign_in(), None);
}

#[test]
fn a_development_user_must_be_a_canonical_identifier() {
    for user in [
        "someone",
        "1",
        &USER.to_uppercase(),
        " 019b0c5e-0000-7000-8000-000000000001",
    ] {
        assert_eq!(
            config("local", &text(user), &text(KEY)),
            Err(ConfigError::DevelopmentUserInvalid),
            "{user:?}"
        );
    }
}

#[test]
fn a_development_key_is_long_and_plain() {
    let shortest = "a".repeat(DevelopmentKey::MIN_LENGTH);
    let longest = "a".repeat(DevelopmentKey::MAX_LENGTH);
    for key in [shortest.as_str(), longest.as_str(), KEY] {
        assert!(config("local", &text(USER), &text(key)).is_ok(), "{key}");
    }
    let too_short = "a".repeat(DevelopmentKey::MIN_LENGTH - 1);
    let too_long = "a".repeat(DevelopmentKey::MAX_LENGTH + 1);
    let with_space = format!("{} {}", "a".repeat(20), "b".repeat(20));
    let with_separator = format!("{};{}", "a".repeat(20), "b".repeat(20));
    let not_ascii = "\u{e9}".repeat(DevelopmentKey::MIN_LENGTH);
    for key in [
        too_short.as_str(),
        too_long.as_str(),
        with_space.as_str(),
        with_separator.as_str(),
        not_ascii.as_str(),
    ] {
        assert_eq!(
            config("local", &text(USER), &text(key)),
            Err(ConfigError::DevelopmentKeyInvalid),
            "{key:?}"
        );
    }
}

#[test]
fn a_key_matches_itself_and_nothing_else() {
    let config = config("local", &text(USER), &text(KEY)).unwrap();
    let key = config.development_sign_in().unwrap().key();
    assert!(key.matches(KEY));
    assert_eq!(key.expose(), KEY);

    let mut last_differs = KEY.to_owned();
    last_differs.pop();
    last_differs.push('!');
    let mut first_differs = KEY.to_owned();
    first_differs.replace_range(0..1, "!");
    for presented in [
        "",
        &KEY[1..],
        &KEY[..KEY.len() - 1],
        &format!("{KEY}x"),
        &KEY.to_uppercase(),
        &last_differs,
        &first_differs,
    ] {
        assert!(!key.matches(presented), "{presented:?}");
    }
}

#[test]
fn a_variable_that_is_not_text_is_an_error() {
    let unset = Setting::Unset;
    assert_eq!(
        Config::from_settings(&Setting::NotText, &unset, &unset),
        Err(ConfigError::NotText {
            variable: ENVIRONMENT_VARIABLE
        })
    );
    // Also where a text would have been refused, and where the variable
    // would have been ignored: a value of the wrong kind is never passed
    // over in silence.
    for environment in ["local", "production"] {
        assert_eq!(
            config(environment, &Setting::NotText, &unset),
            Err(ConfigError::NotText {
                variable: DEVELOPMENT_USER_VARIABLE
            })
        );
        assert_eq!(
            config(environment, &unset, &Setting::NotText),
            Err(ConfigError::NotText {
                variable: DEVELOPMENT_KEY_VARIABLE
            })
        );
    }
}

#[test]
fn an_error_names_the_variable_and_no_value() {
    let unset = Setting::Unset;
    let error = config("hunter2", &unset, &unset).unwrap_err().to_string();
    assert!(
        error.contains(ENVIRONMENT_VARIABLE) && !error.contains("hunter2"),
        "{error}"
    );
    let error = config("local", &text("hunter2"), &text(KEY))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(DEVELOPMENT_USER_VARIABLE) && !error.contains("hunter2"),
        "{error}"
    );
    let error = config("local", &text(USER), &text("hunter2"))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(DEVELOPMENT_KEY_VARIABLE) && !error.contains("hunter2"),
        "{error}"
    );
    assert!(
        ConfigError::DatabaseMissing
            .to_string()
            .contains(DATABASE_BINDING)
    );
}

#[test]
fn a_key_is_never_shown() {
    let config = config("local", &text(USER), &text(KEY)).unwrap();
    assert!(!format!("{config:?}").contains(KEY));
    assert!(!format!("{:?}", text(KEY)).contains(KEY));
    assert_eq!(format!("{:?}", Setting::Unset), "Unset");
    assert_eq!(format!("{:?}", Setting::NotText), "NotText");
}
