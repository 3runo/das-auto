//! In-memory fakes for the service contracts (rules.md §2 — no network in
//! unit tests; §4 — core has no I/O dependencies, so the fakes carry no
//! state beyond `std::sync::Mutex`).
//!
//! Behind the `fakes` cargo feature so production builds never compile them.

use std::sync::Mutex;

use uuid::Uuid;

use crate::api::{
    AuthError, AuthService, BoxFuture, DeadlineService, DocumentService, RepoError, SignUpOutcome,
    VehicleService,
};
use crate::entities::{Deadline, Document, Vehicle};
use crate::session::{Profile, Session};

/// A ready-made boxed future — no executor needed to run a fake.
fn ready<'a, T: std::marker::Send + std::marker::Sync + 'a>(value: T) -> BoxFuture<'a, T> {
    Box::pin(std::future::ready(value))
}

/// Deterministic `AuthService` for tests.
///
/// Unset fields fall back to `None`/empty (no session), so a test controls
/// exactly what each call returns.
#[derive(Default)]
pub struct FakeAuth {
    pub stored: Mutex<Option<Session>>,
    pub sign_up: Mutex<Option<Result<SignUpOutcome, AuthError>>>,
    pub sign_in: Mutex<Option<Result<Session, AuthError>>>,
    pub restore: Mutex<Option<Result<Option<Session>, AuthError>>>,
    pub restore_sync: Mutex<Option<Option<Session>>>,
    pub sign_out_err: Mutex<Option<AuthError>>,
    pub pkce: Mutex<Option<Result<Session, AuthError>>>,
}

impl Clone for FakeAuth {
    fn clone(&self) -> Self {
        Self {
            stored: Mutex::new(self.stored.lock().unwrap().clone()),
            sign_up: Mutex::new(self.sign_up.lock().unwrap().clone()),
            sign_in: Mutex::new(self.sign_in.lock().unwrap().clone()),
            restore: Mutex::new(self.restore.lock().unwrap().clone()),
            restore_sync: Mutex::new(self.restore_sync.lock().unwrap().clone()),
            sign_out_err: Mutex::new(self.sign_out_err.lock().unwrap().clone()),
            pkce: Mutex::new(self.pkce.lock().unwrap().clone()),
        }
    }
}

impl FakeAuth {
    fn default_session() -> Session {
        Session {
            access_token: "at".into(),
            refresh_token: "rt".into(),
            expires_at: i64::MAX,
            user_id: Uuid::new_v4().to_string(),
            email: "user@teste.com".into(),
            admin_access_token: None,
        }
    }
}

impl AuthService for FakeAuth {
    fn sign_up_email<'a>(
        &'a self,
        _email: &'a str,
        _password: &'a str,
    ) -> BoxFuture<'a, Result<SignUpOutcome, AuthError>> {
        let r = self.sign_up.lock().unwrap().clone();
        match r {
            Some(outcome) => ready(outcome),
            None => {
                let s = Self::default_session();
                *self.stored.lock().unwrap() = Some(s.clone());
                ready(Ok(SignUpOutcome::Authenticated(s)))
            }
        }
    }

    fn sign_in_email<'a>(
        &'a self,
        _email: &'a str,
        _password: &'a str,
    ) -> BoxFuture<'a, Result<Session, AuthError>> {
        let r = self.sign_in.lock().unwrap().clone();
        match r {
            Some(result) => ready(result),
            None => {
                let s = Self::default_session();
                *self.stored.lock().unwrap() = Some(s.clone());
                ready(Ok(s))
            }
        }
    }

    fn restore_session(&self) -> BoxFuture<'_, Result<Option<Session>, AuthError>> {
        let explicit = self.restore.lock().unwrap().clone();
        match explicit {
            Some(r) => ready(r),
            None => ready(Ok(self.stored.lock().unwrap().clone())),
        }
    }

    fn restore_session_sync(&self) -> Option<Session> {
        // Prefer an explicit override; otherwise fall back to the stored
        // session (offline-first: no network, no refresh — matches the boot
        // path which must never block on I/O).
        self.restore_sync
            .lock()
            .unwrap()
            .clone()
            .flatten()
            .or_else(|| self.stored.lock().unwrap().clone())
    }

    fn sign_out(&self) -> BoxFuture<'_, Result<(), AuthError>> {
        let err = self.sign_out_err.lock().unwrap().clone();
        *self.stored.lock().unwrap() = None;
        ready(err.map(Err).unwrap_or(Ok(())))
    }

    fn exchange_pkce(
        &self,
        _code: &str,
        _verifier: &str,
    ) -> BoxFuture<'_, Result<Session, AuthError>> {
        let r = self.pkce.lock().unwrap().clone();
        match r {
            Some(result) => ready(result),
            None => {
                let s = Self::default_session();
                *self.stored.lock().unwrap() = Some(s.clone());
                ready(Ok(s))
            }
        }
    }

    fn stored_session(&self) -> Option<Session> {
        self.stored.lock().unwrap().clone()
    }

    fn current_profile(&self) -> Option<Profile> {
        self.stored_session().map(|s| s.profile())
    }
}

/// Deterministic `VehicleService` for tests.
///
/// `create` appends to `rows` (offline-first: local write then server);
/// `remove` filters by id. Error fields, when set, override the default
/// success behavior.
#[derive(Default)]
pub struct FakeVehicles {
    pub rows: Mutex<Vec<Vehicle>>,
    pub list_err: Mutex<Option<RepoError>>,
    pub create_err: Mutex<Option<RepoError>>,
    pub remove_err: Mutex<Option<RepoError>>,
    pub last_payload: Mutex<Option<Vehicle>>,
}

impl Clone for FakeVehicles {
    fn clone(&self) -> Self {
        Self {
            rows: Mutex::new(self.rows.lock().unwrap().clone()),
            list_err: Mutex::new(self.list_err.lock().unwrap().clone()),
            create_err: Mutex::new(self.create_err.lock().unwrap().clone()),
            remove_err: Mutex::new(self.remove_err.lock().unwrap().clone()),
            last_payload: Mutex::new(self.last_payload.lock().unwrap().clone()),
        }
    }
}

impl VehicleService for FakeVehicles {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Vehicle>, RepoError>> {
        if let Some(e) = &*self.list_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        ready(Ok(self.rows.lock().unwrap().clone()))
    }

    fn create(&self, vehicle: Vehicle) -> BoxFuture<'_, Result<Vehicle, RepoError>> {
        if let Some(e) = &*self.create_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        *self.last_payload.lock().unwrap() = Some(vehicle.clone());
        self.rows.lock().unwrap().push(vehicle.clone());
        ready(Ok(vehicle))
    }

    fn remove(&self, id: Uuid) -> BoxFuture<'_, Result<(), RepoError>> {
        if let Some(e) = &*self.remove_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        self.rows.lock().unwrap().retain(|v| v.id != id);
        ready(Ok(()))
    }
}

/// Deterministic `DocumentService` for tests (T2-2): `create` appends,
/// `update` replaces the row with the same id, `remove` filters by id.
#[derive(Default)]
pub struct FakeDocuments {
    pub rows: Mutex<Vec<Document>>,
    pub list_err: Mutex<Option<RepoError>>,
    pub create_err: Mutex<Option<RepoError>>,
    pub update_err: Mutex<Option<RepoError>>,
    pub remove_err: Mutex<Option<RepoError>>,
    pub last_payload: Mutex<Option<Document>>,
}

impl Clone for FakeDocuments {
    fn clone(&self) -> Self {
        Self {
            rows: Mutex::new(self.rows.lock().unwrap().clone()),
            list_err: Mutex::new(self.list_err.lock().unwrap().clone()),
            create_err: Mutex::new(self.create_err.lock().unwrap().clone()),
            update_err: Mutex::new(self.update_err.lock().unwrap().clone()),
            remove_err: Mutex::new(self.remove_err.lock().unwrap().clone()),
            last_payload: Mutex::new(self.last_payload.lock().unwrap().clone()),
        }
    }
}

impl DocumentService for FakeDocuments {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Document>, RepoError>> {
        if let Some(e) = &*self.list_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        ready(Ok(self.rows.lock().unwrap().clone()))
    }

    fn create(&self, document: Document) -> BoxFuture<'_, Result<Document, RepoError>> {
        if let Some(e) = &*self.create_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        *self.last_payload.lock().unwrap() = Some(document.clone());
        self.rows.lock().unwrap().push(document.clone());
        ready(Ok(document))
    }

    fn update(&self, document: Document) -> BoxFuture<'_, Result<Document, RepoError>> {
        if let Some(e) = &*self.update_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        *self.last_payload.lock().unwrap() = Some(document.clone());
        let mut rows = self.rows.lock().unwrap();
        if let Some(slot) = rows.iter_mut().find(|d| d.id == document.id) {
            *slot = document.clone();
        }
        ready(Ok(document))
    }

    fn remove(&self, id: Uuid) -> BoxFuture<'_, Result<(), RepoError>> {
        if let Some(e) = &*self.remove_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        self.rows.lock().unwrap().retain(|d| d.id != id);
        ready(Ok(()))
    }
}

/// Deterministic `DeadlineService` for tests (T2-2): same semantics as
/// [`FakeDocuments`], plus `update` for the "Pago" toggle.
#[derive(Default)]
pub struct FakeDeadlines {
    pub rows: Mutex<Vec<Deadline>>,
    pub list_err: Mutex<Option<RepoError>>,
    pub create_err: Mutex<Option<RepoError>>,
    pub update_err: Mutex<Option<RepoError>>,
    pub remove_err: Mutex<Option<RepoError>>,
    pub last_payload: Mutex<Option<Deadline>>,
}

impl Clone for FakeDeadlines {
    fn clone(&self) -> Self {
        Self {
            rows: Mutex::new(self.rows.lock().unwrap().clone()),
            list_err: Mutex::new(self.list_err.lock().unwrap().clone()),
            create_err: Mutex::new(self.create_err.lock().unwrap().clone()),
            update_err: Mutex::new(self.update_err.lock().unwrap().clone()),
            remove_err: Mutex::new(self.remove_err.lock().unwrap().clone()),
            last_payload: Mutex::new(self.last_payload.lock().unwrap().clone()),
        }
    }
}

impl DeadlineService for FakeDeadlines {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Deadline>, RepoError>> {
        if let Some(e) = &*self.list_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        ready(Ok(self.rows.lock().unwrap().clone()))
    }

    fn create(&self, deadline: Deadline) -> BoxFuture<'_, Result<Deadline, RepoError>> {
        if let Some(e) = &*self.create_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        *self.last_payload.lock().unwrap() = Some(deadline.clone());
        self.rows.lock().unwrap().push(deadline.clone());
        ready(Ok(deadline))
    }

    fn update(&self, deadline: Deadline) -> BoxFuture<'_, Result<Deadline, RepoError>> {
        if let Some(e) = &*self.update_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        *self.last_payload.lock().unwrap() = Some(deadline.clone());
        let mut rows = self.rows.lock().unwrap();
        if let Some(slot) = rows.iter_mut().find(|d| d.id == deadline.id) {
            *slot = deadline.clone();
        }
        ready(Ok(deadline))
    }

    fn remove(&self, id: Uuid) -> BoxFuture<'_, Result<(), RepoError>> {
        if let Some(e) = &*self.remove_err.lock().unwrap() {
            return ready(Err(e.clone()));
        }
        self.rows.lock().unwrap().retain(|d| d.id != id);
        ready(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run<F, T>(fut: F) -> T
    where
        F: std::future::Future<Output = T>,
    {
        futures::executor::block_on(fut)
    }

    fn vehicle(id: Uuid) -> Vehicle {
        Vehicle {
            id,
            user_id: Uuid::new_v4(),
            make: "Fiat".into(),
            model: "Uno".into(),
            version: None,
            year: 2015,
            plate: "ABC1D23".into(),
            renavam: None,
            fuel_type: crate::entities::FuelType::Flex,
            state_uo: "SC".into(),
            created_at: crate::Utc::now(),
            updated_at: crate::Utc::now(),
        }
    }

    fn document(id: Uuid) -> Document {
        let now = crate::Utc::now();
        Document {
            id,
            vehicle_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            name: "CRLV 2025".into(),
            doc_type: crate::entities::DocType::Crlv,
            storage_path: format!("documents/{id}/crlv.pdf"),
            valid_until: None,
            valid_from: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn deadline(id: Uuid) -> Deadline {
        let now = crate::Utc::now();
        Deadline {
            id,
            vehicle_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            kind: crate::entities::DeadlineKind::Ipva,
            label: "IPVA 2026".into(),
            due_on: crate::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
            paid: false,
            deep_link: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn auth_defaults_and_overrides() {
        let f = FakeAuth::default();
        // unset → defaults
        let _s = run(f.sign_in_email("a@b.c", "x")).unwrap();
        assert_eq!(f.current_profile().unwrap().email, "user@teste.com");
        // explicit override
        *f.sign_in.lock().unwrap() = Some(Err(AuthError::BadCredentials));
        assert_eq!(
            run(f.sign_in_email("a@b.c", "x")).unwrap_err(),
            AuthError::BadCredentials
        );
    }

    #[test]
    fn vehicles_crud_round_trip() {
        let f = FakeVehicles::default();
        let v = vehicle(Uuid::new_v4());
        run(f.create(v.clone())).unwrap();
        assert_eq!(run(f.list()).unwrap(), vec![v.clone()]);
        run(f.remove(v.id)).unwrap();
        assert!(run(f.list()).unwrap().is_empty());
    }

    #[test]
    fn documents_crud_round_trip() {
        let f = FakeDocuments::default();
        let d = document(Uuid::new_v4());
        run(f.create(d.clone())).unwrap();
        assert_eq!(run(f.list()).unwrap(), vec![d.clone()]);

        // update replaces the row in place (same id, new name).
        let mut renamed = d.clone();
        renamed.name = "CRLV 2026".into();
        run(f.update(renamed.clone())).unwrap();
        let rows = run(f.list()).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "CRLV 2026");

        run(f.remove(d.id)).unwrap();
        assert!(run(f.list()).unwrap().is_empty());
    }

    #[test]
    fn deadlines_toggle_paid_through_update() {
        let f = FakeDeadlines::default();
        let dl = deadline(Uuid::new_v4());
        run(f.create(dl.clone())).unwrap();

        // "Pagar" → paid silences the alert; "Reabrir" flips it back.
        let mut paid = dl.clone();
        paid.paid = true;
        run(f.update(paid.clone())).unwrap();
        assert!(run(f.list()).unwrap()[0].paid);
        assert!(f.last_payload.lock().unwrap().as_ref().unwrap().paid);

        let mut reopened = paid.clone();
        reopened.paid = false;
        run(f.update(reopened)).unwrap();
        assert!(!run(f.list()).unwrap()[0].paid);

        run(f.remove(dl.id)).unwrap();
        assert!(run(f.list()).unwrap().is_empty());
    }

    #[test]
    fn fake_errors_override_default_success() {
        let docs = FakeDocuments::default();
        *docs.create_err.lock().unwrap() = Some(RepoError::Network);
        assert_eq!(
            run(docs.create(document(Uuid::new_v4()))).unwrap_err(),
            RepoError::Network
        );

        let dls = FakeDeadlines::default();
        *dls.update_err.lock().unwrap() = Some(RepoError::NoSession);
        assert_eq!(
            run(dls.update(deadline(Uuid::new_v4()))).unwrap_err(),
            RepoError::NoSession
        );
    }

    #[test]
    fn repo_error_maps_auth_errors() {
        assert_eq!(
            RepoError::from(AuthError::BadCredentials),
            RepoError::NoSession
        );
        assert_eq!(RepoError::from(AuthError::Network), RepoError::Network);
    }
}
