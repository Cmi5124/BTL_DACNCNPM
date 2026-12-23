//! Typed read-only capabilities. No SQL text, actor, role, path or URL argument exists.
use crate::{
    AppState, analytics,
    auth::Actor,
    error::{ApiError, Result},
    knowledge,
    master::ListQuery,
};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ReadArgs {
    pub warehouse_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub sku: Option<String>,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub granularity: Option<String>,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub limit: Option<u32>,
    pub page: Option<u32>,
}
impl ReadArgs {
    pub fn query(&self) -> Result<ListQuery> {
        if !(1..=20).contains(&self.limit.unwrap_or(20))
            || !(1..=1000).contains(&self.page.unwrap_or(1))
        {
            return Err(ApiError::bad(
                "Agent chỉ đọc tối đa 20 bản ghi/lần, page 1–1000",
            ));
        }
        let q = ListQuery {
            warehouse_id: self.warehouse_id,
            category_id: self.category_id,
            sku: self.sku.clone(),
            start: self.start,
            end: self.end,
            granularity: Some(self.granularity.clone().unwrap_or_else(|| "month".into())),
            kind: self.kind.clone(),
            status: self.status.clone(),
            ..ListQuery::default()
        };
        analytics::validate_query(&q)?;
        Ok(q)
    }
    pub fn require_period(&self) -> Result<()> {
        if self.start.is_none() || self.end.is_none() {
            return Err(ApiError::bad("Tool cần ngày bắt đầu và kết thúc rõ ràng"));
        }
        self.query().map(|_| ())
    }
    pub fn require_sku(&self) -> Result<()> {
        if self.sku.is_none() {
            return Err(ApiError::bad("Tool cần một SKU rõ ràng"));
        }
        self.query().map(|_| ())
    }
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompareArgs {
    pub current: ReadArgs,
    pub previous: ReadArgs,
}
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EmptyArgs {}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(
    tag = "tool",
    content = "arguments",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ToolCall {
    GetInventorySummary(ReadArgs),
    GetInventoryAlerts(ReadArgs),
    GetRestockRecommendations(ReadArgs),
    GetPeriodSummary(ReadArgs),
    GetStockMovements(ReadArgs),
    ComparePeriods(CompareArgs),
    GetWarehouseComparison(ReadArgs),
    GetCategorySummary(ReadArgs),
    GetTopOutboundProducts(ReadArgs),
    GetProductHistory(ReadArgs),
    GetPurchasePriceTrend(ReadArgs),
    GetSlowMovingProducts(ReadArgs),
    GetDeadStockProducts(ReadArgs),
    GetKnowledge(knowledge::Query),
    GetSupportedCapabilities(EmptyArgs),
    GetStorage(super::storage::Args),
}
pub const REGISTRY: [(&str, &str); 16] = [
    (
        "get_inventory_summary",
        "Tồn và giá trị hiện tại trong phạm vi được cấp",
    ),
    (
        "get_inventory_alerts",
        "Vị trí thiếu hoặc dư, theo ngưỡng hiện tại",
    ),
    (
        "get_restock_recommendations",
        "Lượng bổ sung và chi phí giả định theo giá vốn hiện tại",
    ),
    (
        "get_period_summary",
        "Đầu/nhập/xuất/cuối kỳ và số phiếu đã ghi sổ",
    ),
    (
        "get_stock_movements",
        "Ledger được giới hạn/phân trang, theo ngày nghiệp vụ",
    ),
    (
        "compare_periods",
        "Hai kỳ rõ ràng, cùng phạm vi kho/danh mục/SKU",
    ),
    (
        "get_warehouse_comparison",
        "Tồn hiện tại và flow theo các kho được cấp",
    ),
    (
        "get_category_summary",
        "Flow và distinct count theo danh mục",
    ),
    (
        "get_top_outbound_products",
        "Xếp hạng lượng OUT đã ghi sổ, tối đa top 10",
    ),
    ("get_product_history", "Đối soát và timeline của một SKU"),
    (
        "get_purchase_price_trend",
        "Giá receipt-weighted theo tháng của một SKU",
    ),
    (
        "get_slow_moving_products",
        "Tồn dương và OUT 1–5 đơn vị/90 ngày, đủ quan sát",
    ),
    (
        "get_dead_stock_products",
        "Tồn dương và không OUT ít nhất 90 ngày, đủ quan sát",
    ),
    (
        "get_knowledge",
        "Nguồn tri thức đã duyệt, có version/source/authority",
    ),
    (
        "get_supported_capabilities",
        "Registry và giới hạn thật của ứng dụng",
    ),
    ("get_storage", "Đọc sơ đồ, ô chứa, SKU, sức chứa, đề xuất nhập/lấy, tối ưu và lịch sử di chuyển trong kho được cấp"),
];
impl ToolCall {
    pub fn name(&self) -> &'static str {
        match self {
            Self::GetInventorySummary(_) => REGISTRY[0].0,
            Self::GetInventoryAlerts(_) => REGISTRY[1].0,
            Self::GetRestockRecommendations(_) => REGISTRY[2].0,
            Self::GetPeriodSummary(_) => REGISTRY[3].0,
            Self::GetStockMovements(_) => REGISTRY[4].0,
            Self::ComparePeriods(_) => REGISTRY[5].0,
            Self::GetWarehouseComparison(_) => REGISTRY[6].0,
            Self::GetCategorySummary(_) => REGISTRY[7].0,
            Self::GetTopOutboundProducts(_) => REGISTRY[8].0,
            Self::GetProductHistory(_) => REGISTRY[9].0,
            Self::GetPurchasePriceTrend(_) => REGISTRY[10].0,
            Self::GetSlowMovingProducts(_) => REGISTRY[11].0,
            Self::GetDeadStockProducts(_) => REGISTRY[12].0,
            Self::GetKnowledge(_) => REGISTRY[13].0,
            Self::GetSupportedCapabilities(_) => REGISTRY[14].0,
            Self::GetStorage(_) => REGISTRY[15].0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolResult {
    pub tool: String,
    pub authority: String,
    pub source: String,
    pub as_of: Value,
    pub scope: Value,
    pub data: Value,
    pub partial: bool,
}

pub fn parse_proposal(value: Value) -> Result<ToolCall> {
    serde_json::from_value(value)
        .map_err(|_| ApiError::bad("Tool hoặc typed arguments không nằm trong allowlist"))
}

// Re-read the actual session and role for EVERY invocation. Arguments cannot
// provide identity, inherited scope or authority, including on retries.
pub async fn authorized_actor(state: &AppState, original: &Actor) -> Result<Actor> {
    let current=sqlx::query_as::<_,Actor>("SELECT u.id,u.username,u.display_name,r.name role,s.token_hash FROM sessions s JOIN users u ON u.id=s.user_id JOIN user_roles ur ON ur.user_id=u.id JOIN roles r ON r.id=ur.role_id WHERE s.token_hash=$1 AND u.id=$2 AND s.expires_at>now() AND u.active")
        .bind(&original.token_hash).bind(original.id).fetch_optional(&state.pool).await?.ok_or_else(ApiError::unauthorized)?;
    if !["ADMIN", "MANAGER", "STAFF"].contains(&current.role.as_str()) {
        return Err(ApiError::forbidden());
    }
    Ok(current)
}

pub async fn permission_snapshot(state: &AppState, actor: &Actor) -> Result<(String, Vec<Uuid>)> {
    let current=authorized_actor(state,actor).await?;
    let warehouses=sqlx::query_scalar("SELECT id FROM warehouses WHERE $1 OR id IN (SELECT warehouse_id FROM user_warehouses WHERE user_id=$2) ORDER BY id")
        .bind(current.role=="ADMIN").bind(current.id).fetch_all(&state.pool).await?;
    Ok((current.role,warehouses))
}
pub async fn ensure_permissions(state: &AppState, actor: &Actor, expected: &(String, Vec<Uuid>)) -> Result<()> {
    if &permission_snapshot(state,actor).await?!=expected {return Err(ApiError::forbidden());}
    Ok(())
}

fn pick(value: &Value, keys: &[&str]) -> Value {
    Value::Object(
        keys.iter()
            .filter_map(|key| value.get(*key).map(|v| ((*key).to_string(), v.clone())))
            .collect(),
    )
}
fn limited(rows: &[Value], args: &ReadArgs) -> Value {
    let limit = args.limit.unwrap_or(20) as usize;
    let page = args.page.unwrap_or(1) as usize;
    let start = (page - 1) * limit;
    let selected = rows
        .iter()
        .skip(start)
        .take(limit)
        .cloned()
        .collect::<Vec<_>>();
    json!({"records":selected,"returned":selected.len(),"total":rows.len(),"page":page,"limit":limit,"truncated":start>0 || start+selected.len()<rows.len()})
}
fn limited_collections(collections: &[(&str, &[Value])], args: &ReadArgs) -> Value {
    let budget = args.limit.unwrap_or(20) as usize;
    let mut quotas = vec![0_usize; collections.len()];
    let mut remaining = budget;
    // Allocate from total collection sizes, independent of the requested page.
    // This keeps each collection's page width stable, without skipped records.
    while remaining > 0 {
        let mut allocated = false;
        for (index, (_, source)) in collections.iter().enumerate() {
            if remaining > 0 && quotas[index] < source.len() {
                quotas[index] += 1;
                remaining -= 1;
                allocated = true;
            }
        }
        if !allocated {
            break;
        }
    }
    Value::Object(
        collections
            .iter()
            .enumerate()
            .map(|(index, (key, source))| {
                let scoped = ReadArgs {
                    limit: Some(quotas[index] as u32),
                    ..args.clone()
                };
                let mut preview = limited(source, &scoped);
                preview["shared_tool_record_budget"] = json!(budget);
                preview["omitted_by_budget"] = json!(quotas[index] == 0 && !source.is_empty());
                ((*key).to_string(), preview)
            })
            .collect(),
    )
}
fn rows(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or(&[])
}

pub fn capabilities() -> Value {
    json!({"tools":REGISTRY.iter().map(|(name,responsibility)|json!({"name":name,"responsibility":responsibility})).collect::<Vec<_>>(),
        "planner":"DETERMINISTIC","model_assisted_planning":"DISABLED_EXECUTION_AUTHORITY","model_interpretation":"DISABLED_BY_CONFIGURATION",
        "read_only":true,"maximum_steps":4,"maximum_tool_attempts":4,"maximum_llm_calls":2,"maximum_transient_retries":1,
        "maximum_records_per_tool":20,"maximum_context_entries":5,"overall_timeout_seconds":30,"tool_timeout_seconds":5,
        "human_confirmation_workflows":["prepare stock IN/OUT", "ADMIN/MANAGER approve or reject stock document", "storage allocation/transfer/stocktake through scoped business forms"],"unsupported":["sales revenue/profit","historical monetary valuation","forecasting","direct inventory mutation","autonomous approval","role mutation","SQL","shell","filesystem","arbitrary network","credentials","background goals","knowledge self-update"]})
}

pub async fn execute(state: &AppState, original: &Actor, call: &ToolCall) -> Result<ToolResult> {
    execute_view(state,original,call,super::conversation::View::Standard).await
}

pub(super) async fn execute_view(state: &AppState, original: &Actor, call: &ToolCall, view:super::conversation::View) -> Result<ToolResult> {
    use super::conversation::View;
    let actor = authorized_actor(state, original).await?;
    if let ToolCall::GetStorage(args)=call {
        let data=super::storage::execute(state,&actor,args).await?;
        let partial=data.as_object().is_some_and(|map|map.values().any(|v|v["truncated"]==true));
        return Ok(ToolResult{tool:call.name().into(),authority:"LIVE_DATABASE".into(),source:"PostgreSQL physical storage since cutover".into(),as_of:json!(Utc::now()),scope:json!({"warehouse_id":args.warehouse_id}),data,partial});
    }
    if let ToolCall::GetKnowledge(query) = call {
        let data = crate::knowledge_graph::retrieve_augmented(query, &actor.role);
        if data["status"] == "INVALID_REQUEST" {
            return Err(ApiError::bad("Knowledge query vượt typed bounds"));
        }
        return Ok(ToolResult {
            tool: call.name().into(),
            authority: "VERSIONED_KNOWLEDGE".into(),
            source: format!(
                "Approved local knowledge {}",
                data["knowledge_version"].as_str().unwrap_or("unavailable")
            ),
            as_of: json!(Utc::now()),
            scope: json!({"role_policy":"CURRENT_AUTHENTICATED_ROLE_APPROVED_KNOWLEDGE","role":actor.role}),
            partial: data["status"] == "PARTIAL",
            data,
        });
    }
    if matches!(call, ToolCall::GetSupportedCapabilities(_)) {
        let mut policy=capabilities();
        policy["supported_roles"]=json!(["ADMIN","MANAGER","STAFF"]);
        policy["model_interpretation"]=json!(if state.agent_llm_enabled {"LOCAL_ROLE_SCOPED_RAG"} else {"DISABLED_BY_CONFIGURATION"});
        policy["model_has_execution_authority"]=json!(false);
        policy["transaction_preparation_requires_user_confirmation"]=json!(true);
        return Ok(ToolResult {
            tool: call.name().into(),
            authority: "APPROVED_SYSTEM_POLICY".into(),
            source: "Compiled typed tool registry".into(),
            as_of: json!(Utc::now()),
            scope: json!({}),
            data: policy,
            partial: false,
        });
    }
    if let ToolCall::ComparePeriods(args) = call {
        args.current.require_period()?;
        args.previous.require_period()?;
        if args.current.warehouse_id != args.previous.warehouse_id
            || args.current.category_id != args.previous.category_id
            || args.current.sku != args.previous.sku
            || args.current.kind != args.previous.kind
        {
            return Err(ApiError::bad("So sánh hai kỳ cần cùng phạm vi dữ liệu"));
        }
        let current = analytics::data(state, &actor, &args.current.query()?).await?;
        // Recheck role/session even between this tool's two database reads.
        let latest = authorized_actor(state, original).await?;
        let previous = analytics::data(state, &latest, &args.previous.query()?).await?;
        let now = current["metrics"]["outbound"]
            .as_i64()
            .ok_or_else(|| ApiError::bad("Invalid aggregate quantity"))?;
        let before = previous["metrics"]["outbound"]
            .as_i64()
            .ok_or_else(|| ApiError::bad("Invalid aggregate quantity"))?;
        let growth = if before == 0 {
            None
        } else {
            Some(
                (rust_decimal::Decimal::from(now - before) * rust_decimal::Decimal::from(100)
                    / rust_decimal::Decimal::from(before))
                .round_dp_with_strategy(6, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
                .to_string(),
            )
        };
        return Ok(ToolResult {
            tool: call.name().into(),
            authority: "LIVE_DATABASE".into(),
            source: "PostgreSQL authorized ledger analytics".into(),
            as_of: current["as_of"].clone(),
            scope: json!(args),
            data: json!({"current":{"period":current["period"],"metrics":pick(&current["metrics"],&["opening_stock","inbound","outbound","closing_stock","posted_count"])},"previous":{"period":previous["period"],"metrics":pick(&previous["metrics"],&["opening_stock","inbound","outbound","closing_stock","posted_count"])},"outbound_growth_percent":growth,"status":if before==0 {"UNDEFINED_ZERO_DENOMINATOR"} else {"DEFINED"},"unit":"GOODS_QUANTITY_NOT_REVENUE"}),
            partial: false,
        });
    }
    let args = match call {
        ToolCall::GetInventorySummary(a)
        | ToolCall::GetInventoryAlerts(a)
        | ToolCall::GetRestockRecommendations(a)
        | ToolCall::GetPeriodSummary(a)
        | ToolCall::GetStockMovements(a)
        | ToolCall::GetWarehouseComparison(a)
        | ToolCall::GetCategorySummary(a)
        | ToolCall::GetTopOutboundProducts(a)
        | ToolCall::GetProductHistory(a)
        | ToolCall::GetPurchasePriceTrend(a)
        | ToolCall::GetSlowMovingProducts(a)
        | ToolCall::GetDeadStockProducts(a) => a,
        _ => return Err(ApiError::bad("Unsupported registry dispatch")),
    };
    let query = args.query()?;
    if let Some(warehouse) = args.warehouse_id {
        actor.scope(&state.pool, warehouse).await?;
    }
    if !matches!(
        call,
        ToolCall::GetInventorySummary(_)
            | ToolCall::GetInventoryAlerts(_)
            | ToolCall::GetRestockRecommendations(_)
    ) {
        args.require_period()?;
    }
    if matches!(
        call,
        ToolCall::GetProductHistory(_) | ToolCall::GetPurchasePriceTrend(_)
    ) {
        args.require_sku()?;
    }
    if let ToolCall::GetStockMovements(_) = call {
        let (start, end) = analytics::validate_query(&query)?;
        let limit = args.limit.unwrap_or(20) as i64;
        let mut data:Value=sqlx::query_scalar("SELECT coalesce(jsonb_agg(to_jsonb(r) ORDER BY occurred_at DESC,code,id),'[]') FROM (SELECT m.id,m.occurred_at,m.quantity_delta,m.unit_cost::text,CASE WHEN NOT $11::boolean THEN m.balance_after END balance_after,p.sku,p.name,w.code warehouse_code,t.code,t.kind FROM stock_movements m JOIN stock_transactions t ON t.id=m.transaction_id JOIN products p ON p.id=m.product_id JOIN warehouses w ON w.id=m.warehouse_id WHERE (NOT $11::boolean OR t.created_by=$2) AND ($1 OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=$2 AND uw.warehouse_id=m.warehouse_id)) AND ($3::uuid IS NULL OR m.warehouse_id=$3) AND ($4::uuid IS NULL OR p.category_id=$4) AND ($5::text IS NULL OR p.sku=$5) AND m.occurred_at>=$6::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND m.occurred_at<($7::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND ($8::text IS NULL OR t.kind=$8) ORDER BY m.occurred_at DESC,t.code,m.id LIMIT $9 OFFSET $10) r")
            .bind(actor.role=="ADMIN").bind(actor.id).bind(args.warehouse_id).bind(args.category_id).bind(&args.sku).bind(start).bind(end).bind(&args.kind).bind(limit+1).bind((args.page.unwrap_or(1) as i64-1)*limit).bind(analytics::own_documents(state, &actor)).fetch_one(&state.pool).await?;
        let all = data
            .as_array_mut()
            .ok_or_else(|| ApiError::bad("Invalid ledger projection"))?;
        let more = all.len() > limit as usize;
        all.truncate(limit as usize);
        return Ok(ToolResult {
            tool: call.name().into(),
            authority: "LIVE_DATABASE".into(),
            source: "PostgreSQL scoped posted movements".into(),
            as_of: json!(Utc::now()),
            scope: json!(args),
            data: json!({"records":all,"returned":all.len(),"has_more":more,"page":args.page.unwrap_or(1),"limit":limit,"order":"BUSINESS_TIME_DESC","unit":"GOODS_QUANTITY"}),
            partial: more || args.page.unwrap_or(1) > 1,
        });
    }
    let report = analytics::data(state, &actor, &query).await?;
    let history = &report["historical"];
    let data = match call {
        ToolCall::GetInventorySummary(_) => {
            let mut summary = json!({"metrics":pick(&report["metrics"],&["current_quantity","inventory_value","total_skus","inventory_positions","low_stock_count","overstock_count"]),"valuation_basis":"CURRENT_INVENTORY"});
            super::counts::add_breakdown(&mut summary["metrics"], rows(&report["inventory"]));
            let inventory = rows(&report["inventory"]);
            if matches!(view,View::Groups | View::AvailableGroups) {
                let mut groups=std::collections::BTreeMap::new();
                for row in inventory {
                    if view==View::AvailableGroups && row["quantity"]==0 {continue}
                    let name=row["category_name"].as_str().ok_or_else(||ApiError::bad("Thiếu tên nhóm hàng"))?;
                    let id=row["category_id"].as_str().ok_or_else(||ApiError::bad("Thiếu mã nhóm hàng"))?;
                    groups.entry((name,id)).or_insert_with(std::collections::HashSet::new).insert(&row["sku"]);
                }
                let rows=groups.into_iter().map(|((name,_),codes)|json!({"name":name,"skus":codes.len()})).collect::<Vec<_>>();
                summary["groups"]=limited(&rows,args);
            } else if args.sku.is_some() || view!=View::Standard {
                let available=inventory.iter().filter(|r|r["quantity"].as_u64().unwrap_or_default()>0)
                    .map(|r|&r["sku"]).collect::<std::collections::HashSet<_>>();
                let positions = inventory.iter()
                    .filter(|r|match view {
                        View::Available=>r["quantity"].as_u64().unwrap_or_default()>0,
                        View::Empty=>r["quantity"]==0 && !available.contains(&r["sku"]),
                        _=>true
                    })
                    .map(|r| {
                        pick(
                            r,
                            &[
                                "sku",
                                "name",
                                "warehouse_code",
                                "quantity",
                                "average_cost",
                                "inventory_value",
                            ],
                        )
                    })
                    .collect::<Vec<_>>();
                summary["positions"] = limited(&positions, args);
            }
            summary
        }
        ToolCall::GetInventoryAlerts(_) => {
            let alerts = rows(&report["inventory"])
                .iter()
                .filter(|r| r["stock_status"] != "NORMAL")
                .cloned()
                .collect::<Vec<_>>();
            let mut metrics = pick(&report["metrics"], &["low_stock_count", "overstock_count"]);
            if let Some(products) = alerts.iter().map(|row| row["product_id"].as_str())
                .collect::<Option<std::collections::HashSet<_>>>() {
                metrics["alert_skus"] = json!(products.len());
            }
            json!({"positions":limited(&alerts,args),"metrics":metrics,"policy":"CURRENT_THRESHOLDS"})
        }
        ToolCall::GetRestockRecommendations(_) => {
            let needs = rows(&report["inventory"])
                .iter()
                .filter(|r| r["recommended_quantity"].as_i64().unwrap_or(0) > 0)
                .map(|r| {
                    pick(
                        r,
                        &[
                            "product_id",
                            "warehouse_id",
                            "warehouse_code",
                            "sku",
                            "name",
                            "quantity",
                            "recommended_quantity",
                            "average_cost",
                            "estimated_restock_cost",
                        ],
                    )
                })
                .collect::<Vec<_>>();
            json!({"recommendations":limited(&needs,args),"estimated_restock_cost":report["metrics"]["estimated_restock_cost"],"price_assumption":"CURRENT_AVERAGE_COST","automatic_purchase":false})
        }
        ToolCall::GetPeriodSummary(_) => {
            let mut summary = json!({"period":report["period"],"metrics":pick(&report["metrics"],&["opening_stock","inbound","outbound","closing_stock","posted_count"]),"historical_metrics":history["metrics"],"monetary_valuation":"UNSUPPORTED","balance_basis":"ALL_POSTED_TYPES","flow_kind_filter":args.kind});
            if report["document_scope"] == "SELF" {
                summary["document_scope"] = json!("SELF");
                summary["balance_basis"] = json!("OWN_POSTED_DOCUMENTS");
            } else if state.web_auth.is_some() {
                summary["document_scope"] = json!(if args.warehouse_id.is_some() {
                    "WAREHOUSE"
                } else if actor.role == "ADMIN" {
                    "ALL"
                } else {
                    "REGION"
                });
            }
            summary
        }
        ToolCall::GetWarehouseComparison(_) => {
            let previews = limited_collections(
                &[
                    ("current_positions", rows(&report["warehouse_comparison"])),
                    ("period_flows", rows(&history["warehouse_flows"])),
                ],
                args,
            );
            json!({"current_positions":previews["current_positions"],"period_flows":previews["period_flows"],"period":report["period"]})
        }
        ToolCall::GetCategorySummary(_) => {
            json!({"period":report["period"],"categories":limited(rows(&history["category_flows"]),args),"distinct_count_policy":"DO_NOT_SUM_DOCUMENT_COUNTS_ACROSS_CATEGORIES"})
        }
        ToolCall::GetTopOutboundProducts(_) => {
            json!({"period":report["period"],"ranking":limited(rows(&report["top_outbound"]),args),"ranking_limit":10,"unit":"POSTED_OUTBOUND_QUANTITY_NOT_REVENUE"})
        }
        ToolCall::GetProductHistory(_) => {
            let previews = limited_collections(
                &[
                    ("positions", rows(&report["product_report"])),
                    ("timeline", rows(&report["timeline"])),
                    ("daily_rolling", rows(&history["daily"])),
                ],
                args,
            );
            json!({"period":report["period"],"sku":args.sku,"positions":previews["positions"],"timeline":previews["timeline"],"daily_rolling":previews["daily_rolling"],"granularity":report["granularity"],"preview_order":"BUSINESS_TIME_ASC","rolling_basis":"7_OR_30_CALENDAR_DAYS_INCLUDING_ZERO_FLOW","monetary_valuation":"UNSUPPORTED"})
        }
        ToolCall::GetPurchasePriceTrend(_) => {
            json!({"period":report["period"],"sku":args.sku,"monthly_prices":limited(rows(&history["purchase_price_trend"]),args),"basis":"RECEIPT_QUANTITY_WEIGHTED_PRICE","preview_order":"BUSINESS_MONTH_ASC"})
        }
        ToolCall::GetSlowMovingProducts(_) => {
            json!({"as_of_date":args.end,"positions":limited(rows(&history["slow_moving"]),args),"classification_policy":history["classification_policy"],"coverage":history["coverage"]})
        }
        ToolCall::GetDeadStockProducts(_) => {
            json!({"as_of_date":args.end,"positions":limited(rows(&history["dead_stock"]),args),"classification_policy":history["classification_policy"],"coverage":history["coverage"]})
        }
        _ => return Err(ApiError::bad("Invalid read tool dispatch")),
    };
    let partial = data
        .as_object()
        .is_some_and(|object| object.values().any(|value| value["truncated"] == true));
    Ok(ToolResult {
        tool: call.name().into(),
        authority: "LIVE_DATABASE".into(),
        source: "PostgreSQL authorized inventory/posted ledger analytics".into(),
        as_of: report["as_of"].clone(),
        scope: json!(args),
        data,
        partial,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_record_budget_preserves_collection_pagination() {
        let records = (0..7).map(|n| json!(n)).collect::<Vec<_>>();
        let collections = [
            ("positions", records.as_slice()),
            ("timeline", records.as_slice()),
            ("daily", records.as_slice()),
        ];
        let mut gathered = [Vec::new(), Vec::new(), Vec::new()];
        for page in 1..=7 {
            let result = limited_collections(
                &collections,
                &ReadArgs {
                    limit: Some(5),
                    page: Some(page),
                    ..ReadArgs::default()
                },
            );
            let mut total = 0;
            for (index, (key, _)) in collections.iter().enumerate() {
                total += result[key]["returned"].as_u64().unwrap();
                gathered[index].extend(result[key]["records"].as_array().unwrap().iter().cloned());
            }
            assert!(total <= 5);
        }
        for actual in gathered {
            assert_eq!(actual, records);
        }
        let tiny = limited_collections(
            &collections,
            &ReadArgs {
                limit: Some(1),
                page: Some(2),
                ..ReadArgs::default()
            },
        );
        assert_eq!(tiny["positions"]["records"], json!([1]));
        assert_eq!(tiny["daily"]["returned"], 0);
        assert_eq!(tiny["daily"]["omitted_by_budget"], true);
        assert_eq!(tiny["daily"]["truncated"], true);
        let empty = limited_collections(&[("empty", &[])], &ReadArgs::default());
        assert_eq!(empty["empty"]["records"], json!([]));
        assert_eq!(empty["empty"]["truncated"], false);
    }
}
