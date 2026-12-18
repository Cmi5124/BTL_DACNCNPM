//! Closed physical-storage intents. No mutation route is exposed as a tool.
use super::{
    phrase,
    tools::{ReadArgs, ToolCall},
};
use crate::{
    AppState,
    auth::Actor,
    error::{ApiError, Result},
    locations,
};
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Layout,
    Location,
    FindProduct,
    Available,
    Utilization,
    Putaway,
    Picking,
    Transfers,
    Optimization,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Args {
    pub warehouse_id: Uuid,
    pub operation: Operation,
    pub sku: Option<String>,
    pub location_code: Option<String>,
    pub quantity: Option<i64>,
    pub limit: Option<u32>,
}

pub fn plan(query: &str, args: &ReadArgs) -> Option<std::result::Result<ToolCall, &'static str>> {
    let q = crate::knowledge::normalized(query);
    if ["la gi", "dinh nghia", "giai thich"]
        .iter()
        .any(|term| phrase(&q, term))
    {
        return None;
    }
    let code = query
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-')
                .to_uppercase()
        })
        .find(|w| w.starts_with("WH") && w.contains('-'));
    let has = |terms: &[&str]| terms.iter().any(|term| phrase(&q, term));
    let operation = if code.is_some() {
        Operation::Location
    } else if has(&["putaway", "goi y o nhap", "de xuat vi tri nhap"]) {
        Operation::Putaway
    } else if has(&["picking", "goi y o lay", "de xuat vi tri lay"]) {
        Operation::Picking
    } else if has(&["sap xep kho", "toi uu vi tri", "gom o"]) {
        Operation::Optimization
    } else if has(&["lich su di chuyen", "phieu di chuyen"]) {
        Operation::Transfers
    } else if has(&["suc chua", "su dung khong gian", "utilization"]) {
        Operation::Utilization
    } else if has(&["o trong", "bin trong", "vi tri trong"]) {
        Operation::Available
    } else if has(&["so do kho", "khu day ke"]) {
        Operation::Layout
    } else if args.sku.is_some()
        && has(&[
            "nam dau",
            "o dau",
            "nhung o nao",
            "vi tri nao",
            "tim vi tri",
            "tong theo o",
        ])
    {
        Operation::FindProduct
    } else {
        return None;
    };
    let Some(warehouse) = args.warehouse_id else {
        return Some(Err("NEEDS_CLARIFICATION"));
    };
    if args.sku.is_some()
        && !matches!(
            operation,
            Operation::FindProduct
                | Operation::Putaway
                | Operation::Picking
                | Operation::Optimization
        )
    {
        return Some(Err("NEEDS_CLARIFICATION"));
    }
    let quantity = if matches!(operation, Operation::Putaway | Operation::Picking) {
        let numbers = query
            .split_whitespace()
            .filter_map(|w| w.parse::<i64>().ok())
            .collect::<Vec<_>>();
        if numbers.len() != 1 || !(1..=1_000_000_000).contains(&numbers[0]) || args.sku.is_none() {
            return Some(Err("NEEDS_CLARIFICATION"));
        }
        Some(numbers[0])
    } else {
        None
    };
    Some(Ok(ToolCall::GetStorage(Args {
        warehouse_id: warehouse,
        operation,
        sku: args.sku.clone(),
        location_code: code,
        quantity,
        limit: args.limit,
    })))
}

pub async fn execute(state: &AppState, actor: &Actor, args: &Args) -> Result<Value> {
    actor.scope(&state.pool, args.warehouse_id).await?;
    let valid = match args.operation {
        Operation::Location => {
            args.location_code.is_some() && args.sku.is_none() && args.quantity.is_none()
        }
        Operation::FindProduct => {
            args.sku.is_some() && args.location_code.is_none() && args.quantity.is_none()
        }
        Operation::Putaway | Operation::Picking => {
            args.sku.is_some() && args.quantity.is_some() && args.location_code.is_none()
        }
        Operation::Optimization => args.location_code.is_none() && args.quantity.is_none(),
        _ => args.sku.is_none() && args.location_code.is_none() && args.quantity.is_none(),
    };
    if !valid {
        return Err(ApiError::bad(
            "Arguments do not match the selected storage operation",
        ));
    }
    let limit = args.limit.unwrap_or(20);
    if !(1..=20).contains(&limit) {
        return Err(ApiError::bad("Storage tool limit 1–20"));
    }
    let filter = locations::Filter {
        warehouse_id: Some(args.warehouse_id),
        page_size: Some(limit.into()),
        ..Default::default()
    };
    let mut data=match args.operation {
        Operation::Layout=>locations::layout(State(state.clone()),actor.clone(),Query(filter)).await?.0,
        Operation::FindProduct=>{
            let sku=args.sku.clone().filter(|s|!s.is_empty()).ok_or_else(||ApiError::bad("Cần mã hàng cụ thể"))?;
            let mut value=locations::list(State(state.clone()),actor.clone(),Query(locations::Filter{sku:Some(sku.clone()),..filter})).await?.0;
            let total:i64=sqlx::query_scalar("SELECT coalesce(sum(i.quantity),0)::bigint FROM inventory_locations i JOIN products p ON p.id=i.product_id WHERE i.warehouse_id=$1 AND p.sku=$2").bind(args.warehouse_id).bind(sku).fetch_one(&state.pool).await?;
            value["total_quantity"]=json!(total);value
        },
        Operation::Available=>sqlx::query_scalar("SELECT jsonb_build_object('items',coalesce((SELECT jsonb_agg(to_jsonb(l) ORDER BY code) FROM (SELECT * FROM location_capacity WHERE warehouse_id=$1 AND effective_active AND maximum_capacity>0 AND used_capacity=0 ORDER BY code LIMIT $2) l),'[]'),'total',(SELECT count(*) FROM location_capacity WHERE warehouse_id=$1 AND effective_active AND maximum_capacity>0 AND used_capacity=0))").bind(args.warehouse_id).bind(i64::from(limit)).fetch_one(&state.pool).await?,
        Operation::Location=>{
            let code=args.location_code.as_ref().filter(|s|!s.is_empty() && s.len()<=120).ok_or_else(||ApiError::bad("Cần mã ô đầy đủ"))?;
            let id:Uuid=sqlx::query_scalar("SELECT id FROM warehouse_locations WHERE warehouse_id=$1 AND code=$2").bind(args.warehouse_id).bind(code).fetch_optional(&state.pool).await?.ok_or_else(ApiError::missing)?;
            locations::detail(State(state.clone()),actor.clone(),Path(id)).await?.0
        },
        Operation::Utilization=>locations::utilization(State(state.clone()),actor.clone(),Query(filter)).await?.0,
        Operation::Putaway|Operation::Picking=>{
            let input=locations::RecommendationInput{warehouse_id:args.warehouse_id,sku:args.sku.clone().ok_or_else(||ApiError::bad("Cần mã hàng"))?,quantity:args.quantity.ok_or_else(||ApiError::bad("Cần số lượng"))?,kind:if matches!(args.operation,Operation::Putaway){"IN"}else{"OUT"}.into()};
            locations::recommend(state,actor,&input).await?
        },
        Operation::Optimization=>locations::optimization(State(state.clone()),actor.clone(),Query(filter)).await?.0,
        Operation::Transfers=>{
            sqlx::query_scalar("SELECT jsonb_build_object('items',coalesce(jsonb_agg(to_jsonb(t) ORDER BY created_at DESC,id),'[]'),'limit',$2,'total',(SELECT count(*) FROM location_transfers WHERE warehouse_id=$1)) FROM (SELECT code,status,created_at,id FROM location_transfers WHERE warehouse_id=$1 ORDER BY created_at DESC,id LIMIT $2) t").bind(args.warehouse_id).bind(i64::from(limit)).fetch_one(&state.pool).await?
        }
    };
    let known_total = data["total"].as_u64();
    let mut remaining = limit as usize;
    for key in [
        "items",
        "children",
        "inventory",
        "allocations",
        "recommendations",
        "zones",
        "states",
        "fragmented",
        "category_placement",
        "movements",
    ] {
        if let Some(rows) = data[key].as_array() {
            let total = if key == "items" {
                known_total.unwrap_or(rows.len() as u64)
            } else {
                rows.len() as u64
            };
            let take = remaining.min(rows.len());
            remaining -= take;
            data[key] = json!({"records":rows.iter().take(take).cloned().collect::<Vec<_>>(),"returned":take,"total":total,"limit":limit,"source_returned":rows.len(),"omitted_by_budget":take==0 && total>0,"truncated":(take as u64)<total,"shared_tool_record_budget":limit});
        }
    }
    if data["allocations"]["truncated"] == true {
        data["complete_plan_returned"] = json!(false);
        data["must_regenerate_in_form"] = json!(true);
    }
    data["operation"] = json!(args.operation);
    data["write_authority"] = json!(false);
    data["history_basis"] = json!("PHYSICAL_LOCATIONS_SINCE_CUTOVER");
    Ok(data)
}
