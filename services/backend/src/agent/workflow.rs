//! Client-held draft context is untrusted input. Revalidate catalog/scope on every turn.
use super::{Input, drafts, phrase, tools};
use crate::{
    AppState,
    auth::Actor,
    error::{ApiError, Result},
    knowledge, master,
};
use axum::{
    Json,
    extract::{Path, State},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DraftLine {
    pub sku: String,
    pub quantity: Option<i64>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DraftContext {
    pub kind: String,
    pub warehouse: Option<String>,
    pub items: Vec<DraftLine>,
    pub unit_cost: Option<String>,
    pub supplier: Option<String>,
}
fn answer(message: &str, context: &DraftContext, suggestions: Vec<Value>) -> Value {
    json!({"status":"NEEDS_CLARIFICATION","answer":message,"transaction_proposal":null,"draft_context":context,"suggestions":suggestions})
}
fn suggestion(label: String, query: String) -> Value {
    json!({"label":label,"query":query})
}
pub async fn prepare(
    state: &AppState,
    actor: &Actor,
    input: &Input,
    target: &str,
) -> Result<Value> {
    if actor.web_duty(state, crate::auth::WebDuty::Prepare).is_err() {
        return Ok(json!({"status":"FORBIDDEN_ACTION","answer":"Chỉ nhân viên kho được lập phiếu nhập hoặc xuất.","suggestions":[]}));
    }
    let kind = match target {
        "Nhập kho" => "IN",
        "Xuất kho" => "OUT",
        _ => {
            return Ok(
                json!({"status":"NEEDS_CLARIFICATION","answer":"Bạn muốn nhập hay xuất hàng?","draft_context":null,"suggestions":[]}),
            );
        }
    };
    if input
        .draft_context
        .as_ref()
        .is_some_and(|c| !["IN", "OUT"].contains(&c.kind.as_str()))
    {
        return Err(ApiError::bad("Loại phiếu trong lượt chat không hợp lệ"));
    }
    let new_draft = ["nhap hang", "xuat hang", "nhap kho", "xuat kho"]
        .contains(&knowledge::normalized(&input.query).as_str());
    let mut context = input
        .draft_context
        .clone()
        .filter(|c| c.kind == kind && !new_draft)
        .unwrap_or(DraftContext {
            kind: kind.into(),
            warehouse: None,
            items: vec![],
            unit_cost: None,
            supplier: None,
        });
    if !["IN", "OUT"].contains(&context.kind.as_str())
        || context.items.len() > 20
        || context.warehouse.as_ref().is_some_and(|s| s.len() > 40)
        || context.supplier.as_ref().is_some_and(|s| s.len() > 40)
        || context.items.iter().any(|i| {
            i.sku.len() > 64
                || !drafts::code_token(&i.sku.to_lowercase(), "sp")
                || i.quantity
                    .is_some_and(|n| !(1..=1_000_000_000).contains(&n))
        })
    {
        return Err(ApiError::bad("Thông tin lượt lập phiếu không hợp lệ"));
    }
    if let Some(price) = &context.unit_cost {
        master::price(price)?;
    }
    let q = knowledge::normalized(&input.query);
    if ["bo luot", "huy luot", "lam lai", "khong lap nua"]
        .iter()
        .any(|s| phrase(&q, s))
    {
        return Ok(
            json!({"status":"SUPPORTED","answer":"Đã bỏ lượt lập phiếu trong chat; chưa thay đổi dữ liệu kho.","draft_context":null,"suggestions":[]}),
        );
    }
    let warehouses: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT id,code,name FROM warehouses WHERE active ORDER BY code")
            .fetch_all(&state.pool)
            .await?;
    let mut explicit = warehouses
        .iter()
        .filter(|(_, code, name)| {
            phrase(&q, code) || phrase(&q, name.strip_prefix("Kho ").unwrap_or(name))
        })
        .map(|w| w.1.clone())
        .collect::<Vec<_>>();
    if phrase(&q, "hn") {
        explicit.push("WH001".into());
    }
    if phrase(&q, "hcm") || phrase(&q, "tphcm") {
        explicit.push("WH002".into());
    }
    for token in q.split_whitespace().filter(|w| drafts::code_token(w, "wh")) {
        explicit.push(token.to_uppercase());
    }
    explicit.sort();
    explicit.dedup();
    if explicit.len() > 1 {
        return Ok(answer(
            "Một phiếu chỉ dùng một kho. Bạn muốn thực hiện tại kho nào?",
            &context,
            vec![],
        ));
    }
    if let Some(code) = explicit.first() {
        context.warehouse = Some(code.clone());
    }
    let allowed = tools::permission_snapshot(state, actor).await?.1;
    let selected = if let Some(code) = &context.warehouse {
        let Some((id, _, _)) = warehouses.iter().find(|w| w.1 == *code) else {
            return Ok(answer(
                "Kho không tồn tại hoặc đã ngừng hoạt động. Chọn lại kho được cấp quyền.",
                &context,
                vec![],
            ));
        };
        actor.scope(&state.pool, *id).await?;
        Some(*id)
    } else {
        input.warehouse_id.or_else(|| {
            if allowed.len() == 1 {
                Some(allowed[0])
            } else {
                None
            }
        })
    };
    if let Some(id) = selected {
        actor.scope(&state.pool, id).await?;
    }
    if selected
        .zip(input.warehouse_id)
        .is_some_and(|(a, b)| a != b)
    {
        return Ok(answer(
            "Kho trong lượt lập phiếu khác bộ lọc. Hãy chọn lại bộ lọc hoặc bắt đầu lượt mới.",
            &context,
            vec![],
        ));
    }
    let raw = input
        .query
        .split_whitespace()
        .map(|w| w.trim_matches([',', ';', ':']))
        .collect::<Vec<_>>();
    let mut seen = std::collections::HashSet::new();
    let mut incoming = Vec::new();
    for (index, word) in raw.iter().enumerate() {
        let sku = word.to_uppercase();
        if !drafts::code_token(&sku.to_lowercase(), "sp") {
            continue;
        }
        if !seen.insert(sku.clone()) {
            return Ok(answer(
                "Mã sản phẩm bị lặp trong câu hỏi. Mỗi mã chỉ cần ghi một lần.",
                &context,
                vec![],
            ));
        }
        let quantity = raw
            .get(index + 1)
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|n| (1..=1_000_000_000).contains(n));
        incoming.push(DraftLine { sku, quantity });
    }
    if q.split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .filter(|part| *part == ["so", "luong"])
        .count()
        > 1
    {
        return Ok(answer(
            "Có nhiều số lượng riêng. Ghi dạng SP001 2, SP002 3 hoặc sửa từng dòng trong form kiểm tra.",
            &context,
            vec![],
        ));
    }
    let uniform = drafts::raw_after(&input.query, &["so", "luong"])
        .or_else(|| drafts::raw_after(&input.query, &["moi", "ma"]))
        .or_else(|| drafts::raw_after(&input.query, &["moi", "mat", "hang"]));
    if let Some(value) = uniform.and_then(|text| text.parse::<i64>().ok())
        && incoming
            .iter()
            .any(|item| item.quantity.is_some_and(|n| n != value))
    {
        return Ok(answer(
            "Số lượng chung khác số lượng cạnh mã sản phẩm. Chọn một cách ghi rõ ràng trước khi xem phiếu.",
            &context,
            vec![],
        ));
    }
    for item in incoming {
        if let Some(existing) = context.items.iter_mut().find(|i| i.sku == item.sku) {
            *existing = item;
        } else {
            context.items.push(item);
        }
    }
    if context.items.is_empty()
        && let Some(sku) = &input.sku
    {
        context.items.push(DraftLine {
            sku: sku.clone(),
            quantity: None,
        });
    }
    if context.items.len() > 20 {
        return Err(ApiError::bad("Một lượt lập phiếu tối đa 20 mã"));
    }
    let numeric_reply = raw.first().is_some_and(|word| {
        word.chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || c == '-')
    });
    let bare = if numeric_reply
        && (raw.len() == 1
            || (raw.len() == 2
                && ["cai", "chiec", "bo"].contains(&knowledge::normalized(raw[1]).as_str())))
    {
        raw.first().copied()
    } else {
        None
    };
    if let Some(text) = uniform.or(bare)
        && (uniform.is_some() || context.items.len() == 1)
    {
        let quantity = text
            .trim_end_matches([',', ';'])
            .parse::<i64>()
            .ok()
            .filter(|n| (1..=1_000_000_000).contains(n));
        for item in &mut context.items {
            item.quantity = quantity;
        }
        if quantity.is_none() && !context.items.is_empty() {
            return Ok(answer(
                "Số lượng cần là số nguyên từ 1 đến 1.000.000.000. Bạn muốn bao nhiêu?",
                &context,
                vec![],
            ));
        }
    }
    if let Some(price) = drafts::raw_after(&input.query, &["don", "gia"]) {
        if !price.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(answer(
                "Đơn giá cần ghi liền chữ số, ví dụ đơn giá 250000.",
                &context,
                vec![],
            ));
        }
        master::price(price)?;
        context.unit_cost = Some(price.into());
    }
    let suppliers = q
        .split_whitespace()
        .filter(|s| drafts::code_token(s, "sup"))
        .collect::<Vec<_>>();
    if suppliers.len() > 1 {
        return Ok(answer(
            "Chọn một nhà cung cấp cho mỗi phiếu nhập.",
            &context,
            vec![],
        ));
    }
    if let Some(code) = suppliers.first() {
        context.supplier = Some(code.to_uppercase());
    }
    let Some(warehouse_id) = selected else {
        let options = warehouses
            .iter()
            .filter(|w| allowed.contains(&w.0))
            .take(10)
            .map(|(_, code, name)| suggestion(format!("{code} · {name}"), code.clone()))
            .collect();
        return Ok(answer(
            if kind == "OUT" {
                "Bạn muốn xuất hàng từ kho nào? Chọn một kho được cấp quyền dưới đây."
            } else {
                "Bạn muốn nhập hàng vào kho nào?"
            },
            &context,
            options,
        ));
    };
    let Some((_, code, _)) = warehouses.iter().find(|w| w.0 == warehouse_id) else {
        return Err(ApiError::bad("Kho không còn hoạt động"));
    };
    context.warehouse = Some(code.clone());
    if context.items.is_empty() {
        let options:Vec<(String,String,i64)>=sqlx::query_as("SELECT p.sku,p.name,coalesce(i.quantity,0) FROM products p LEFT JOIN inventory i ON i.product_id=p.id AND i.warehouse_id=$1 WHERE p.active AND p.sku ~ '^SP[0-9]+$' AND ($2 OR coalesce(i.quantity,0)>0) ORDER BY p.sku LIMIT 5").bind(warehouse_id).bind(kind=="IN").fetch_all(&state.pool).await?;
        return Ok(answer(
            "Bạn muốn nhập/xuất mặt hàng nào? Ghi mã sản phẩm hoặc chọn gợi ý; số tồn dưới đây là của kho đã chọn.",
            &context,
            options
                .into_iter()
                .map(|(sku, name, quantity)| {
                    suggestion(format!("{sku} · {name} · còn {quantity}"), sku)
                })
                .collect(),
        ));
    }
    let skus = context
        .items
        .iter()
        .map(|i| i.sku.clone())
        .collect::<Vec<_>>();
    let catalog:Vec<(String,String,i64)>=sqlx::query_as("SELECT p.sku,p.name,coalesce(i.quantity,0) FROM products p LEFT JOIN inventory i ON i.product_id=p.id AND i.warehouse_id=$1 WHERE p.active AND p.sku=ANY($2) ORDER BY p.sku").bind(warehouse_id).bind(&skus).fetch_all(&state.pool).await?;
    if catalog.len() != context.items.len() {
        return Ok(answer(
            "Có mã không tồn tại hoặc ngừng hoạt động. Sửa mã hoặc bắt đầu lượt mới; chưa tạo phiếu.",
            &context,
            vec![],
        ));
    }
    if context.items.iter().any(|i| i.quantity.is_none()) {
        let details = catalog
            .iter()
            .map(|(sku, name, quantity)| format!("{sku} ({name}): còn {quantity}"))
            .collect::<Vec<_>>()
            .join("; ");
        let options = [1, 5, 10]
            .into_iter()
            .filter(|n| kind == "IN" || catalog.iter().all(|r| r.2 >= *n))
            .map(|n| {
                suggestion(
                    if context.items.len() == 1 {
                        format!("{n} sản phẩm")
                    } else {
                        format!("Mỗi mã {n}")
                    },
                    format!("mỗi mã {n}"),
                )
            })
            .collect();
        return Ok(answer(
            &format!(
                "{details}. Bạn muốn {} bao nhiêu? Ghi số lượng cho từng mã hoặc 'mỗi mã 5'.",
                if kind == "IN" { "nhập" } else { "xuất" }
            ),
            &context,
            options,
        ));
    }
    let mut canonical = format!(
        "{} kho {} ",
        if kind == "IN" { "Nhập" } else { "Xuất" },
        code
    );
    for item in &context.items {
        canonical.push_str(&format!(
            "{} {}, ",
            item.sku,
            item.quantity.unwrap_or_default()
        ));
    }
    if let Some(price) = &context.unit_cost {
        canonical.push_str(&format!(" đơn giá {price}"));
    }
    if let Some(supplier) = &context.supplier {
        canonical.push_str(&format!(" {supplier}"));
    }
    let mut resolved = input.clone();
    resolved.query = canonical;
    resolved.warehouse_id = Some(warehouse_id);
    resolved.draft_context = None;
    let mut result = drafts::prepare(state, actor, &resolved, target).await?;
    result["draft_context"] = json!(context);
    result["suggestions"] = json!([]);
    Ok(result)
}

pub fn review_target(query: &str) -> Option<&'static str> {
    let q = knowledge::normalized(query);
    let approve = phrase(&q, "duyet") || phrase(&q, "ghi so") || phrase(&q, "approve");
    let reject = phrase(&q, "tu choi") || phrase(&q, "reject");
    match (approve, reject) {
        (true, false) => Some("post"),
        (false, true) => Some("cancel"),
        _ => None,
    }
}
pub async fn review(state: &AppState, actor: &Actor, input: &Input, action: &str) -> Result<Value> {
    if actor.web_duty(state, crate::auth::WebDuty::Review).is_err()
        || !["ADMIN", "MANAGER"].contains(&actor.role.as_str()) {
        return Ok(
            json!({"status":"FORBIDDEN_ACTION","answer":"Tài khoản này không được duyệt hoặc từ chối phiếu qua trợ lý.","suggestions":[]}),
        );
    }
    if let Some(w) = input.warehouse_id {
        actor.scope(&state.pool, w).await?;
    }
    let tokens = input
        .query
        .split_whitespace()
        .map(|s| {
            s.trim_matches([',', ';', ':', '.', '(', ')'])
                .to_uppercase()
        })
        .filter(|s| s.len() >= 3)
        .collect::<Vec<_>>();
    let found:Vec<(Uuid,Uuid)>=sqlx::query_as("SELECT id,warehouse_id FROM stock_transactions WHERE upper(code)=ANY($1) OR upper(id::text)=ANY($1) ORDER BY id LIMIT 2").bind(&tokens).fetch_all(&state.pool).await?;
    if found.len() != 1 {
        let pending:Vec<(String,String)>=sqlx::query_as("SELECT t.code,w.name FROM stock_transactions t JOIN warehouses w ON w.id=t.warehouse_id WHERE t.status='PENDING' AND ($1 OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=$2 AND uw.warehouse_id=t.warehouse_id)) AND ($3::uuid IS NULL OR t.warehouse_id=$3) ORDER BY t.created_at,t.id LIMIT 5").bind(actor.role=="ADMIN").bind(actor.id).bind(input.warehouse_id).fetch_all(&state.pool).await?;
        let verb = if action == "post" {
            "duyệt"
        } else {
            "từ chối"
        };
        let options = pending
            .into_iter()
            .map(|(code, name)| {
                suggestion(format!("{code} · {name}"), format!("{verb} phiếu {code}"))
            })
            .collect::<Vec<_>>();
        return Ok(
            json!({"status":"NEEDS_CLARIFICATION","answer":"Ghi đúng một mã phiếu cần xử lý. Có thể chọn phiếu chờ duyệt dưới đây; chưa thay đổi dữ liệu.","suggestions":options}),
        );
    }
    let (id, warehouse) = found[0];
    actor.scope(&state.pool, warehouse).await?;
    if input.warehouse_id.is_some_and(|chosen| chosen != warehouse) {
        return Err(ApiError::bad("Phiếu khác kho đang chọn"));
    }
    let data:Value=sqlx::query_scalar("SELECT jsonb_build_object('id',t.id,'code',t.code,'kind',t.kind,'status',t.status,'warehouse_id',t.warehouse_id,'warehouse_code',w.code,'warehouse_name',w.name,'occurred_at',t.occurred_at,'items',(SELECT coalesce(jsonb_agg(jsonb_build_object('product_id',i.product_id,'sku',p.sku,'name',p.name,'quantity',i.quantity,'unit_cost',i.unit_cost::text) ORDER BY p.sku),'[]') FROM stock_transaction_items i JOIN products p ON p.id=i.product_id WHERE i.transaction_id=t.id)) FROM stock_transactions t JOIN warehouses w ON w.id=t.warehouse_id WHERE t.id=$1").bind(id).fetch_one(&state.pool).await?;
    if data["status"] != "PENDING" {
        return Ok(
            json!({"status":"NEEDS_CLARIFICATION","answer":"Phiếu không còn ở trạng thái chờ duyệt; hãy kiểm tra lại trạng thái hiện tại.","suggestions":[]}),
        );
    }
    let mut preview = data;
    preview["action"] = json!(action);
    preview["requires_confirmation"] = json!(true);
    Ok(
        json!({"status":"SUPPORTED","answer":"Kiểm tra chi tiết phiếu bên dưới rồi xác nhận. Chưa duyệt hoặc từ chối phiếu.","transaction_action":preview,"suggestions":[]}),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Confirmation {
    transaction_id: Uuid,
    action: String,
    expected_code: String,
}
// This endpoint is called only by the explicit confirmation UI, never by model tools.
pub async fn confirm(
    State(state): State<AppState>,
    actor: Actor,
    Json(input): Json<Confirmation>,
) -> Result<Json<Value>> {
    let current = tools::authorized_actor(&state, &actor).await?;
    current.web_duty(&state, crate::auth::WebDuty::Review)?;
    current.manager()?;
    if !["post", "cancel"].contains(&input.action.as_str())
        || input.expected_code.is_empty()
        || input.expected_code.len() > 100
    {
        return Err(ApiError::bad("Thao tác xác nhận không hợp lệ"));
    }
    let detail = crate::transactions::detail(
        State(state.clone()),
        current.clone(),
        Path(input.transaction_id),
    )
    .await?
    .0;
    if detail["status"] != "PENDING" || detail["code"] != input.expected_code {
        return Err(ApiError::conflict(
            "Phiếu đã thay đổi trạng thái hoặc khác bản xem trước. Tra cứu lại trước khi xác nhận.",
        ));
    }
    let latest = tools::authorized_actor(&state, &actor).await?;
    latest.manager()?;
    crate::transactions::transition(
        State(state),
        latest,
        Path((input.transaction_id, input.action)),
    )
    .await
}
