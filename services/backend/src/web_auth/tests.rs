use super::*;
use axum::{
    Form, Router,
    routing::{get, post},
};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;

fn fixture(id: Uuid) -> Settings {
    Settings::parse(&json!({"google":{"client_id":"fixture.apps.googleusercontent.com","client_secret":"test-only"},
        "accounts":[{"user_id":id,"gmail":"example.test@gmail.com"}]}).to_string()).unwrap()
}
fn test_state(pool: sqlx::PgPool, id: Uuid, url: Option<String>) -> AppState {
    let mut state = AppState::new(pool);
    let mut service = WebAuth::new(fixture(id));
    service.test_url = url;
    state.web_auth = Some(Arc::new(service));
    state
}
fn peer() -> ConnectInfo<SocketAddr> {
    ConnectInfo("127.0.0.1:5555".parse().unwrap())
}
async fn start(state: &AppState) -> Callback {
    let Json(result) = google_start(State(state.clone()), peer()).await.unwrap();
    let url = reqwest::Url::parse(result["url"].as_str().unwrap()).unwrap();
    let fields: HashMap<_, _> = url.query_pairs().collect();
    assert_eq!(url.host_str(), Some("accounts.google.com"));
    assert_eq!(fields["redirect_uri"], REDIRECT);
    assert_eq!(fields["scope"], "openid email");
    assert_eq!(fields["code_challenge_method"], "S256");
    assert_eq!(fields["code_challenge"].len(), 43);
    assert_eq!(fields["state"], result["state"].as_str().unwrap());
    assert!(!fields.contains_key("client_secret"));
    Callback {
        browser: serde_json::from_value(result["browser"].clone()).unwrap(),
        state: serde_json::from_value(result["state"].clone()).unwrap(),
        code: "test-code".into(),
    }
}
#[test]
fn rejects_conflicting_accounts_and_unverified_profiles() {
    let id = Uuid::new_v4();
    let config = fixture(id);
    let profile = json!({"email":"EXAMPLETEST@gmail.com","email_verified":true,"sub":"test"});
    assert_eq!(config.google_account(&profile).unwrap().user_id, id);
    for key in ["email", "email_verified", "sub"] {
        let mut value = profile.clone();
        value[key] = Value::Null;
        assert!(config.google_account(&value).is_err());
    }
    assert!(
        config
            .google_account(
                &json!({"email":"somebody@gmail.com","email_verified":true,"sub":"test"})
            )
            .is_err()
    );
    assert!(
        config
            .google_account(
                &json!({"email":"exampletest@gmail.com","email_verified":false,"sub":"test"})
            )
            .is_err()
    );
    for bad in [
        "@gmail.com",
        "hi@gmail.com.invalid",
        "a..b@gmail.com",
        "a+tag@gmail.com",
        "0901234567",
    ] {
        assert!(login_email(bad).is_none());
    }
    for (other, email) in [
        (id, "another@gmail.com"),
        (Uuid::new_v4(), "example.test@gmail.com"),
    ] {
        assert!(Settings::parse(&json!({"accounts":[{"user_id":id,"gmail":"exampletest@gmail.com"},{"user_id":other,"gmail":email}]}).to_string()).is_none());
    }
}
#[test]
fn school_requires_verified_workspace_and_exact_provisioned_address() {
    let id = Uuid::new_v4();
    let mut settings = fixture(id);
    settings.accounts[0].gmail = "student.1@eaut.edu.vn".into();
    let valid = json!({"email":"Student.1@EAUT.EDU.VN","hd":"eaut.edu.vn","email_verified":true,"sub":"school-fixture"});
    assert_eq!(settings.google_account(&valid).unwrap().user_id, id);
    for (key, value) in [
        ("hd", Value::Null),
        ("hd", json!("other.edu.vn")),
        ("email_verified", json!(false)),
        ("email", json!("student1@eaut.edu.vn")),
        ("email", json!("student.1@gmail.com")),
        ("email", json!("student.1@eaut.edu.vn.invalid")),
        ("email", json!("other@eaut.edu.vn")),
    ] {
        let mut profile = valid.clone();
        profile[key] = value;
        assert!(settings.google_account(&profile).is_err());
    }
    assert!(login_email(&format!("{}@eaut.edu.vn", "a".repeat(64))).is_some());
    assert!(login_email(&format!("{}@eaut.edu.vn", "a".repeat(65))).is_none());
}
#[tokio::test]
async fn state_expiry_replay_and_provider_failure() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/ai_ims_test_consumer_47")
        .unwrap();
    let state = test_state(pool, Uuid::new_v4(), Some("http://127.0.0.1:0".into()));
    let mut bad = start(&state).await;
    let original = bad.state;
    bad.state = Uuid::new_v4();
    let replay = Callback {
        state: original,
        browser: bad.browser,
        code: bad.code.clone(),
    };
    assert_eq!(
        google_finish(State(state.clone()), Json(bad))
            .await
            .unwrap_err()
            .0,
        401
    );
    assert_eq!(
        google_finish(State(state.clone()), Json(replay))
            .await
            .unwrap_err()
            .0,
        401
    );
    let old = start(&state).await;
    web(&state)
        .unwrap()
        .lock()
        .unwrap()
        .oauth
        .get_mut(&old.browser)
        .unwrap()
        .created = Instant::now() - TTL;
    assert_eq!(
        google_finish(State(state.clone()), Json(old))
            .await
            .unwrap_err()
            .0,
        401
    );
    let offline = start(&state).await;
    assert_eq!(
        google_finish(State(state.clone()), Json(offline))
            .await
            .unwrap_err()
            .0,
        503
    );
    for _ in 0..7 {
        start(&state).await;
    }
    assert_eq!(google_start(State(state), peer()).await.unwrap_err().0, 429);
}

#[tokio::test]
#[ignore = "requires an isolated consumer QA clone with a separate loopback port"]
async fn google_and_password_use_one_staff_identity() {
    let db = std::env::var("CONSUMER_QA_DB").unwrap();
    let url = reqwest::Url::parse(&db).unwrap();
    assert_eq!(url.host_str(), Some("127.0.0.1"));
    assert!(!matches!(url.port(), Some(15432) | Some(5432) | None));
    let pool = crate::pool(&db).await.unwrap();
    let marker: (String, String) =
        sqlx::query_as("SELECT current_database(),current_setting('techsupply.qa_namespace')")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(marker.0, "ai_ims_test_consumer_47");
    assert!(marker.1.starts_with("ai-ims-test-47-"));
    for (username, email) in [
        ("staff", "Example.Test@gmail.com"),
        ("staff2", "Student.1@eaut.edu.vn"),
    ] {
        check_staff_identity(pool.clone(), username, email).await;
    }
}

async fn check_staff_identity(pool: sqlx::PgPool, username: &'static str, email: &'static str) {
    let id: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE username=$1 AND active")
        .bind(username)
        .fetch_one(&pool)
        .await
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_url = format!("http://{}", listener.local_addr().unwrap());
    let mock=Router::new().route("/token",post(|Form(form):Form<HashMap<String,String>>|async move{
        assert_eq!(form["code_verifier"].len(),64);
        assert_eq!(form["redirect_uri"],REDIRECT);
        Json(json!({"access_token":form["code"]}))
    })).route("/v1/userinfo",get(move |headers:axum::http::HeaderMap|async move{
        let mut profile = json!({"email":email,"email_verified":true,"sub":format!("{username}-{}",headers["authorization"].to_str().unwrap())});
        if email.ends_with("@eaut.edu.vn") {
            profile["hd"] = json!("eaut.edu.vn");
        }
        Json(profile)
    }));
    let server = tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    let mut state = test_state(pool.clone(), id, Some(mock_url));
    Arc::get_mut(state.web_auth.as_mut().unwrap())
        .unwrap()
        .settings
        .accounts[0]
        .gmail = login_email(email).unwrap();
    let secret = Uuid::new_v4().to_string();
    let creds = || {
        Json(Credentials {
            gmail: email.into(),
            password: secret.clone(),
        })
    };
    assert_eq!(
        gmail_login(State(state.clone()), peer(), creds())
            .await
            .unwrap_err()
            .0,
        401
    );
    let flow = start(&state).await;
    let replay = Callback {
        browser: flow.browser,
        state: flow.state,
        code: flow.code.clone(),
    };
    let Json(grant) = google_finish(State(state.clone()), Json(flow))
        .await
        .unwrap();
    assert_eq!(grant["has_password"], false);
    assert_eq!(
        google_finish(State(state.clone()), Json(replay))
            .await
            .unwrap_err()
            .0,
        401
    );
    let actor = auth::Actor {
        id,
        username: username.into(),
        display_name: "QA".into(),
        role: "STAFF".into(),
        token_hash: auth::session_hash(&state, grant["token"].as_str().unwrap()),
    };
    let setup = || {
        Json(Password {
            password: secret.clone(),
        })
    };
    assert!(
        set_password(State(state.clone()), actor.clone(), setup())
            .await
            .is_ok()
    );
    assert_eq!(
        set_password(State(state.clone()), actor, setup())
            .await
            .unwrap_err()
            .0,
        403
    );
    let Json(second) = gmail_login(State(state.clone()), peer(), creds())
        .await
        .unwrap();
    let user: Uuid = sqlx::query_scalar("SELECT user_id FROM sessions WHERE token_hash=$1")
        .bind(auth::session_hash(
            &state,
            second["token"].as_str().unwrap(),
        ))
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(user, id);
    let again = start(&state).await;
    assert_eq!(
        google_finish(State(state.clone()), Json(again))
            .await
            .unwrap()
            .0["has_password"],
        true
    );
    let mut changed = start(&state).await;
    changed.code = "different-provider-subject".into();
    assert_eq!(
        google_finish(State(state), Json(changed))
            .await
            .unwrap_err()
            .0,
        401
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM web_identities WHERE user_id=$1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap(),
        1
    );
    server.abort();
}

#[tokio::test]
async fn retired_portal_endpoints_are_not_served() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/ai_ims_test_consumer_47")
        .unwrap();
    let state = test_state(pool, Uuid::new_v4(), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let router = crate::router(state);
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap()
    });
    let client = reqwest::Client::new();
    let options = client
        .get(format!("{root}/auth/options"))
        .send()
        .await
        .unwrap();
    assert_eq!(options.status(), 200);
    for (method, path) in [
        ("POST", "auth/google/start"),
        ("POST", "auth/google/finish"),
        ("POST", "auth/gmail"),
        ("POST", "auth/password"),
        ("GET", "auth/me"),
        ("PUT", "auth/me"),
        ("POST", "auth/logout"),
        ("GET", "products"),
        ("GET", "orders"),
        ("GET", "orders/example"),
    ] {
        let response = client
            .request(method.parse().unwrap(), format!("{root}/customer/{path}"))
            .send()
            .await
            .unwrap();
        // Two-segment paths can match the generic PUT/DELETE resource route.
        assert!(
            matches!(response.status().as_u16(), 404 | 405),
            "{method} {path}"
        );
    }
    server.abort();
}
