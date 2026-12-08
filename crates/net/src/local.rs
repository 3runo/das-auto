//! Offline-first local services — the MVP path (D5 revision, 2026-12-08).
//!
//! Implements the same service contracts as [`crate::client::SupabaseClient`]
//! but reads and writes the local store instead of the network. Used when
//! `SUPABASE_URL`/`SUPABASE_PUBLISHABLE_KEY` are absent (the default), so the
//! app works with zero cloud dependencies: every write lands in the local
//! store first (optimistic), and the UI reads from the same store — a write
//! is immediately visible, never stale.
//!
//! One [`LocalServices`] instance backs all three data services (expenses,
//! documents, deadlines); the app clones it into each slot via `Arc`.

use std::sync::Arc;

use dasauto_core::api::{
    BoxFuture, DeadlineService, DocumentService, ExpenseService, RepoError, SavedPartsSearchService,
};
use dasauto_core::entities::{Deadline, Document, Expense, SavedPartsSearch};
use dasauto_core::store::{LocalStore, StoreError};
use dasauto_core::Uuid;

/// A bundle of the three per-user data services backed by the local store.
///
/// `Send + Sync` (it only holds an `Arc`); the store itself is the single
/// source of truth.
pub struct LocalServices {
    store: Arc<dyn LocalStore>,
}

impl LocalServices {
    pub fn new(store: Arc<dyn LocalStore>) -> Self {
        Self { store }
    }

    /// Every vehicle id that owns at least one key under `prefix`
    /// (e.g. `dasauto:expenses:<uuid>`). The store's typed per-vehicle
    /// methods are keyed by the vehicle id, so enumerating the keys is the
    /// only way to aggregate without a vehicle registry.
    fn vehicle_ids(&self, prefix: &str) -> Result<Vec<Uuid>, StoreError> {
        let mut ids = Vec::new();
        for key in self.store.keys(prefix)? {
            if let Some(uuid_str) = key.strip_prefix(prefix) {
                if let Ok(id) = Uuid::parse_str(uuid_str) {
                    ids.push(id);
                }
            }
        }
        Ok(ids)
    }

    fn list_expenses(&self) -> Result<Vec<Expense>, StoreError> {
        let mut out = Vec::new();
        for v in self.vehicle_ids("dasauto:expenses:")? {
            for e in self.store.list_expenses(&v)? {
                if e.deleted_at.is_none() {
                    out.push(e);
                }
            }
        }
        // Newest date first (matches the Supabase ordering).
        out.sort_by_key(|a| std::cmp::Reverse(a.occurred_on));
        Ok(out)
    }

    fn list_documents(&self) -> Result<Vec<Document>, StoreError> {
        let mut out = Vec::new();
        for v in self.vehicle_ids("dasauto:documents:")? {
            for d in self.store.list_documents(&v)? {
                if d.deleted_at.is_none() {
                    out.push(d);
                }
            }
        }
        // Newest first (matches the Supabase ordering).
        out.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(out)
    }

    fn list_deadlines(&self) -> Result<Vec<Deadline>, StoreError> {
        let mut out = Vec::new();
        for v in self.vehicle_ids("dasauto:deadlines:")? {
            for d in self.store.list_deadlines(&v)? {
                if d.deleted_at.is_none() {
                    out.push(d);
                }
            }
        }
        // Soonest due first (matches the Supabase ordering).
        out.sort_by_key(|a| a.due_on);
        Ok(out)
    }

    fn list_saved_parts_searches(&self) -> Result<Vec<SavedPartsSearch>, StoreError> {
        let mut out = Vec::new();
        for v in self.vehicle_ids("dasauto:saved_parts_searches:")? {
            for s in self.store.list_saved_parts_searches(&v)? {
                out.push(s);
            }
        }
        // Newest first (matches the Supabase ordering).
        out.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(out)
    }

    /// Delete by id from whichever vehicle's list holds it. Idempotent:
    /// an unknown id is a no-op (matches the soft-delete contract — the row
    /// keeps its history and disappears from `list`).
    fn remove_from<T>(
        &self,
        id: Uuid,
        prefix: &str,
        list: impl Fn(&dyn LocalStore, &Uuid) -> Result<Vec<T>, StoreError>,
        delete: impl Fn(&dyn LocalStore, &Uuid, &Uuid) -> Result<(), StoreError>,
    ) -> Result<(), StoreError>
    where
        T: HasId,
    {
        for v in self.vehicle_ids(prefix)? {
            if let Ok(rows) = list(&*self.store, &v) {
                if rows.iter().any(|r| r.id() == id) {
                    return delete(&*self.store, &v, &id);
                }
            }
        }
        Ok(())
    }
}

/// The small slice of the entity shape the removal sweep needs.
trait HasId {
    fn id(&self) -> Uuid;
}

impl HasId for Expense {
    fn id(&self) -> Uuid {
        self.id
    }
}
impl HasId for Document {
    fn id(&self) -> Uuid {
        self.id
    }
}
impl HasId for Deadline {
    fn id(&self) -> Uuid {
        self.id
    }
}

impl ExpenseService for LocalServices {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Expense>, RepoError>> {
        let result = self.list_expenses().map_err(store_error);
        Box::pin(std::future::ready(result))
    }

    fn create(&self, expense: Expense) -> BoxFuture<'_, Result<Expense, RepoError>> {
        let result = self
            .store
            .upsert_expense(&expense)
            .map_err(store_error)
            .map(|_| expense);
        Box::pin(std::future::ready(result))
    }

    fn update(&self, expense: Expense) -> BoxFuture<'_, Result<Expense, RepoError>> {
        // Same semantics as `create`: the store upserts by id (last-write-wins).
        let result = self
            .store
            .upsert_expense(&expense)
            .map_err(store_error)
            .map(|_| expense);
        Box::pin(std::future::ready(result))
    }

    fn remove(&self, id: Uuid) -> BoxFuture<'_, Result<(), RepoError>> {
        let result = self
            .remove_from(
                id,
                "dasauto:expenses:",
                |store, v| store.list_expenses(v),
                |store, v, id| store.delete_expense(v, id),
            )
            .map_err(store_error);
        Box::pin(std::future::ready(result))
    }
}

impl DocumentService for LocalServices {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Document>, RepoError>> {
        let result = self.list_documents().map_err(store_error);
        Box::pin(std::future::ready(result))
    }

    fn create(&self, document: Document) -> BoxFuture<'_, Result<Document, RepoError>> {
        let result = self
            .store
            .upsert_document(&document)
            .map_err(store_error)
            .map(|_| document);
        Box::pin(std::future::ready(result))
    }

    fn update(&self, document: Document) -> BoxFuture<'_, Result<Document, RepoError>> {
        let result = self
            .store
            .upsert_document(&document)
            .map_err(store_error)
            .map(|_| document);
        Box::pin(std::future::ready(result))
    }

    fn remove(&self, id: Uuid) -> BoxFuture<'_, Result<(), RepoError>> {
        let result = self
            .remove_from(
                id,
                "dasauto:documents:",
                |store, v| store.list_documents(v),
                |store, v, id| store.delete_document(v, id),
            )
            .map_err(store_error);
        Box::pin(std::future::ready(result))
    }
}

impl DeadlineService for LocalServices {
    fn list(&self) -> BoxFuture<'_, Result<Vec<Deadline>, RepoError>> {
        let result = self.list_deadlines().map_err(store_error);
        Box::pin(std::future::ready(result))
    }

    fn create(&self, deadline: Deadline) -> BoxFuture<'_, Result<Deadline, RepoError>> {
        let result = self
            .store
            .upsert_deadline(&deadline)
            .map_err(store_error)
            .map(|_| deadline);
        Box::pin(std::future::ready(result))
    }

    fn update(&self, deadline: Deadline) -> BoxFuture<'_, Result<Deadline, RepoError>> {
        let result = self
            .store
            .upsert_deadline(&deadline)
            .map_err(store_error)
            .map(|_| deadline);
        Box::pin(std::future::ready(result))
    }

    fn remove(&self, id: Uuid) -> BoxFuture<'_, Result<(), RepoError>> {
        let result = self
            .remove_from(
                id,
                "dasauto:deadlines:",
                |store, v| store.list_deadlines(v),
                |store, v, id| store.delete_deadline(v, id),
            )
            .map_err(store_error);
        Box::pin(std::future::ready(result))
    }
}

impl SavedPartsSearchService for LocalServices {
    fn list(&self) -> BoxFuture<'_, Result<Vec<SavedPartsSearch>, RepoError>> {
        let result = self.list_saved_parts_searches().map_err(store_error);
        Box::pin(std::future::ready(result))
    }

    fn save(&self, search: SavedPartsSearch) -> BoxFuture<'_, Result<SavedPartsSearch, RepoError>> {
        let result = self
            .store
            .upsert_saved_parts_search(&search)
            .map_err(store_error)
            .map(|_| search);
        Box::pin(std::future::ready(result))
    }
}

/// Map a store error onto the service contract's error type. The local store
/// cannot produce a "network" failure; a malformed or missing row is a
/// data problem, so `Server` with the message is the honest mapping.
fn store_error(e: StoreError) -> RepoError {
    RepoError::Server {
        status: 500,
        message: e.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dasauto_core::entities::{DeadlineKind, DocType, ExpenseCategory, Vehicle};
    use dasauto_core::store::MemoryStore;
    use dasauto_core::{DateTime, Utc};
    use uuid::Uuid;

    fn store_with_vehicle() -> (Arc<MemoryStore>, Uuid) {
        let store = Arc::new(MemoryStore::default());
        let now = Utc::now();
        let vehicle = Vehicle {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            make: "Fiat".into(),
            model: "Uno".into(),
            version: None,
            year: 2015,
            plate: "ABC1D23".into(),
            renavam: None,
            fuel_type: dasauto_core::entities::FuelType::Flex,
            state_uo: "SC".into(),
            created_at: now,
            updated_at: now,
        };
        store.upsert_vehicle(&vehicle).unwrap();
        (store, vehicle.id)
    }

    fn expense(vehicle_id: Uuid, occurred_on: dasauto_core::NaiveDate) -> Expense {
        let now = Utc::now();
        Expense {
            id: Uuid::new_v4(),
            vehicle_id,
            user_id: Uuid::new_v4(),
            category: ExpenseCategory::Fuel,
            title: "Tanque cheio".into(),
            amount_cents: 250_000,
            occurred_on,
            odometer_km: None,
            location: None,
            notes: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn document(vehicle_id: Uuid) -> Document {
        let now = Utc::now();
        Document {
            id: Uuid::new_v4(),
            vehicle_id,
            user_id: Uuid::new_v4(),
            name: "CRLV 2025".into(),
            doc_type: DocType::Crlv,
            storage_path: "documents/local/crlv.pdf".into(),
            valid_until: None,
            valid_from: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn deadline(vehicle_id: Uuid, due_on: dasauto_core::NaiveDate) -> Deadline {
        let now = Utc::now();
        Deadline {
            id: Uuid::new_v4(),
            vehicle_id,
            user_id: Uuid::new_v4(),
            kind: DeadlineKind::Ipva,
            label: "IPVA 2026".into(),
            due_on,
            paid: false,
            deep_link: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn run<F, T>(fut: F) -> T
    where
        F: std::future::Future<Output = T>,
    {
        futures::executor::block_on(fut)
    }

    #[test]
    fn saved_parts_searches_round_trip_and_sort_newest_first() {
        let store = Arc::new(dasauto_core::store::MemoryStore::new());
        let services = LocalServices::new(store);
        let vehicle_id = Uuid::new_v4();
        let old = saved_search(
            vehicle_id,
            "pastilha",
            Utc::now() - chrono::Duration::hours(1),
        );
        let new = saved_search(vehicle_id, "pastilha", Utc::now());
        run(SavedPartsSearchService::save(&services, old.clone())).unwrap();
        run(SavedPartsSearchService::save(&services, new.clone())).unwrap();
        let list = run(SavedPartsSearchService::list(&services)).unwrap();
        assert_eq!(list.len(), 2);
        // Newest first.
        assert_eq!(list[0].id, new.id);
        assert_eq!(list[1].id, old.id);
        // Upsert by id (last-write-wins) — saving the same id twice keeps one row.
        run(SavedPartsSearchService::save(&services, new.clone())).unwrap();
        let list = run(SavedPartsSearchService::list(&services)).unwrap();
        assert_eq!(list.len(), 2);
    }

    fn saved_search(
        vehicle_id: Uuid,
        query: &str,
        created_at: dasauto_core::DateTime<dasauto_core::Utc>,
    ) -> SavedPartsSearch {
        SavedPartsSearch {
            id: Uuid::new_v4(),
            vehicle_id,
            user_id: Uuid::new_v4(),
            query: query.into(),
            snapshot: serde_json::json!({ "results": [] }),
            created_at,
        }
    }

    #[test]
    fn expenses_round_trip_and_sort_newest_first() {
        let (store, vid) = store_with_vehicle();
        let services = LocalServices::new(store);
        let old = expense(
            vid,
            dasauto_core::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        let new = expense(
            vid,
            dasauto_core::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
        );
        run(ExpenseService::create(&services, old.clone())).unwrap();
        run(ExpenseService::create(&services, new.clone())).unwrap();
        let list = run(ExpenseService::list(&services)).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, new.id, "newest first");
        assert_eq!(list[1].id, old.id);

        // update replaces the row (same id, new title)
        let mut edited = new.clone();
        edited.title = "Tanque cheio (editado)".into();
        run(ExpenseService::update(&services, edited.clone())).unwrap();
        let list = run(ExpenseService::list(&services)).unwrap();
        assert_eq!(list[0].title, "Tanque cheio (editado)");

        // remove deletes the row; unknown id is a no-op
        run(ExpenseService::remove(&services, new.id)).unwrap();
        assert_eq!(run(ExpenseService::list(&services)).unwrap().len(), 1);
        run(ExpenseService::remove(&services, Uuid::new_v4())).unwrap();
    }

    #[test]
    fn documents_round_trip_and_sort_newest_first() {
        let (store, vid) = store_with_vehicle();
        let services = LocalServices::new(store);
        let mut d1 = document(vid);
        d1.created_at = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
        let mut d2 = document(vid);
        d2.created_at = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        run(DocumentService::create(&services, d1.clone())).unwrap();
        run(DocumentService::create(&services, d2.clone())).unwrap();
        let list = run(DocumentService::list(&services)).unwrap();
        assert_eq!(list[0].id, d2.id, "newest first");
        assert_eq!(list[1].id, d1.id);

        let mut edited = d2.clone();
        edited.name = "CRLV 2026".into();
        run(DocumentService::update(&services, edited.clone())).unwrap();
        assert_eq!(
            run(DocumentService::list(&services)).unwrap()[0].name,
            "CRLV 2026"
        );

        run(DocumentService::remove(&services, d1.id)).unwrap();
        assert_eq!(run(DocumentService::list(&services)).unwrap().len(), 1);
    }

    #[test]
    fn deadlines_round_trip_and_sort_soonest_first() {
        let (store, vid) = store_with_vehicle();
        let services = LocalServices::new(store);
        let late = deadline(
            vid,
            dasauto_core::NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        );
        let soon = deadline(
            vid,
            dasauto_core::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
        );
        run(DeadlineService::create(&services, late.clone())).unwrap();
        run(DeadlineService::create(&services, soon.clone())).unwrap();
        let list = run(DeadlineService::list(&services)).unwrap();
        assert_eq!(list[0].id, soon.id, "soonest first");
        assert_eq!(list[1].id, late.id);

        // toggle paid via update
        let mut paid = soon.clone();
        paid.paid = true;
        run(DeadlineService::update(&services, paid.clone())).unwrap();
        let list = run(DeadlineService::list(&services)).unwrap();
        assert!(list.iter().any(|d| d.id == soon.id && d.paid));

        run(DeadlineService::remove(&services, late.id)).unwrap();
        assert_eq!(run(DeadlineService::list(&services)).unwrap().len(), 1);
    }

    #[test]
    fn soft_deleted_rows_do_not_appear_in_list() {
        let (store, vid) = store_with_vehicle();
        let services = LocalServices::new(store);
        let e = expense(
            vid,
            dasauto_core::NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
        );
        run(ExpenseService::create(&services, e.clone())).unwrap();
        let mut soft = e.clone();
        soft.deleted_at = Some(Utc::now());
        // A soft-deleted row written straight to the store must not surface.
        services.store.upsert_expense(&soft).unwrap();
        assert!(run(ExpenseService::list(&services)).unwrap().is_empty());
    }

    #[test]
    fn rows_from_different_vehicles_are_aggregated() {
        let store = Arc::new(MemoryStore::default());
        let now = Utc::now();
        let v1 = Vehicle {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            make: "Fiat".into(),
            model: "Uno".into(),
            version: None,
            year: 2015,
            plate: "ABC1D23".into(),
            renavam: None,
            fuel_type: dasauto_core::entities::FuelType::Flex,
            state_uo: "SC".into(),
            created_at: now,
            updated_at: now,
        };
        let v2 = Vehicle {
            id: Uuid::new_v4(),
            ..v1.clone()
        };
        store.upsert_vehicle(&v1).unwrap();
        store.upsert_vehicle(&v2).unwrap();
        let services = LocalServices::new(store);
        let e1 = expense(
            v1.id,
            dasauto_core::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        let e2 = expense(
            v2.id,
            dasauto_core::NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
        );
        run(ExpenseService::create(&services, e1)).unwrap();
        run(ExpenseService::create(&services, e2)).unwrap();
        assert_eq!(run(ExpenseService::list(&services)).unwrap().len(), 2);
    }
}
