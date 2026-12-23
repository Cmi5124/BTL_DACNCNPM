//! Prepare an editable proposal only. Creating/submitting uses existing transaction APIs.
use super::{Input, phrase, tools};
use crate::{AppState, auth::Actor, error::{ApiError, Result}, knowledge, master};
use serde_json::{Value, json};
use uuid::Uuid;

fn clarification(message: &str) -> Value {
    json!({"status":"NEEDS_CLARIFICATION","answer":message,"transaction_proposal":null})
}

pub(super) fn code_token(token: &str, prefix: &str) -> bool {
    token.strip_prefix(prefix).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

pub(super) fn raw_after<'a>(query: &'a str, pattern: &[&str]) -> Option<&'a str> {
    let words=query.split_whitespace().collect::<Vec<_>>();
    words.windows(pattern.len()+1).find(|part|part.iter().take(pattern.len()).zip(pattern).all(|(word,expected)|knowledge::normalized(word)==*expected))
        .map(|part|part[pattern.len()].trim_end_matches([',',';']))
}

pub async fn prepare(state: &AppState, actor: &Actor, input: &Input, target: &str) -> Result<Value> {
    if actor.web_duty(state, crate::auth::WebDuty::Prepare).is_err() {
        return Ok(json!({"status":"FORBIDDEN_ACTION","answer":"Chỉ nhân viên kho được lập phiếu nhập hoặc xuất.","suggestions":[]}));
    }
    let q = knowledge::normalized(&input.query);
    let words = q.split_whitespace().collect::<Vec<_>>();
    let kind = match target { "Nhập kho" => "IN", "Xuất kho" => "OUT", _ => return Ok(clarification("Bạn muốn lập phiếu nhập hay phiếu xuất? Hãy chọn một loại cho mỗi phiếu.")) };
    let warehouse_codes = words.iter().filter(|w| code_token(w,"wh")).map(|w|w.to_uppercase()).collect::<std::collections::BTreeSet<_>>();
    let mut requested = warehouse_codes.into_iter().collect::<Vec<_>>();
    if phrase(&q,"ha noi") || phrase(&q,"hn") { requested.push("WH001".into()); }
    if phrase(&q,"ho chi minh") || phrase(&q,"hcm") || phrase(&q,"tphcm") { requested.push("WH002".into()); }
    requested.sort();requested.dedup();
    if requested.len()>1 { return Ok(clarification("Một phiếu chỉ thuộc một kho. Chọn rõ kho thực hiện trước khi chuẩn bị phiếu.")); }
    let warehouses: Vec<Value> = sqlx::query_scalar("SELECT jsonb_build_object('id',w.id,'code',w.code,'name',w.name) FROM warehouses w WHERE w.active AND ($1 OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=$2 AND uw.warehouse_id=w.id)) ORDER BY w.code")
        .bind(actor.role=="ADMIN").bind(actor.id).fetch_all(&state.pool).await?;
    let explicit = if let Some(code)=requested.first() {
        let identity:Option<Uuid>=sqlx::query_scalar("SELECT id FROM warehouses WHERE code=$1 AND active").bind(code).fetch_optional(&state.pool).await?;
        let Some(id)=identity else { return Ok(clarification("Mã kho không tồn tại hoặc đã ngừng hoạt động. Hãy chọn kho đang hoạt động được cấp quyền.")); };
        actor.scope(&state.pool,id).await?;Some(id)
    } else {None};
    if let Some(id)=input.warehouse_id { actor.scope(&state.pool,id).await?; }
    if explicit.zip(input.warehouse_id).is_some_and(|(a,b)|a!=b) {
        return Ok(clarification("Kho trong câu hỏi khác bộ lọc đang chọn. Chọn lại kho hoặc sửa câu hỏi để tránh lập nhầm phiếu."));
    }
    let selected=explicit.or(input.warehouse_id);
    let warehouse=if let Some(id)=selected {
        warehouses.iter().find(|w|w["id"]==json!(id))
    } else if warehouses.len()==1 {warehouses.first()} else {None};
    let Some(warehouse)=warehouse else { return Ok(clarification(&format!("Để chuẩn bị phiếu {}, cần kho, mã sản phẩm và số lượng. Hãy chọn Kho ở bộ lọc hoặc ghi mã kho (ví dụ WH001) trong câu hỏi; mình chưa tự chọn kho hay tạo phiếu.",if kind=="OUT" {"xuất"}else{"nhập"}))); };
    let warehouse_id:Uuid=serde_json::from_value(warehouse["id"].clone()).map_err(|_|ApiError::bad("Kho không hợp lệ"))?;

    let mut sku_tokens=words.iter().filter(|w|code_token(w,"sp")).map(|w|w.to_uppercase()).collect::<Vec<_>>();
    let raw_tokens=input.query.split_whitespace().collect::<Vec<_>>();
    let first_count = raw_tokens.windows(4).find_map(|part| {
        if part[1..].iter().map(|word|knowledge::normalized(word)).collect::<Vec<_>>()==["ma","dau","tien"] {part[0].parse::<usize>().ok()} else {None}
    }).or_else(||raw_tokens.windows(5).find_map(|part|if part[1..].iter().map(|word|knowledge::normalized(word)).collect::<Vec<_>>()==["mat","hang","dau","tien"] {part[0].parse::<usize>().ok()} else {None}));
    if first_count.is_some_and(|n|!(1..=20).contains(&n)) { return Ok(clarification("Mỗi lần chuẩn bị tối đa 20 mã sản phẩm. Ghi số mã từ 1 đến 20.")); }
    if !sku_tokens.is_empty() && first_count.is_some() { return Ok(clarification("Chọn danh sách mã cụ thể hoặc các mã đầu tiên, không dùng cả hai cách trong cùng yêu cầu.")); }
    // A selected SKU is explicit user context; it is never inferred from a model answer.
    if sku_tokens.is_empty() && first_count.is_none() && let Some(sku)=&input.sku {sku_tokens.push(sku.clone());}
    if sku_tokens.len()>20 {return Ok(clarification("Mỗi lần chuẩn bị tối đa 20 mã sản phẩm."));}
    let unique=sku_tokens.iter().collect::<std::collections::HashSet<_>>();
    if unique.len()!=sku_tokens.len() {return Ok(clarification("Một mã xuất hiện nhiều lần. Hãy ghi mỗi mã một lần và số lượng tương ứng."));}
    let catalog: Vec<Value> = if let Some(count)=first_count {
        sqlx::query_scalar("SELECT jsonb_build_object('product_id',p.id,'sku',p.sku,'name',p.name,'unit_cost',p.purchase_price::text,'available_quantity',coalesce(i.quantity,0)) FROM products p LEFT JOIN inventory i ON i.product_id=p.id AND i.warehouse_id=$1 WHERE p.active ORDER BY p.sku,p.id LIMIT $2")
            .bind(warehouse_id).bind(count as i64).fetch_all(&state.pool).await?
    } else {
        if sku_tokens.is_empty() {return Ok(clarification("Ghi mã sản phẩm và số lượng, ví dụ: Xuất SP001 số lượng 5 kho WH001. Hoặc ghi rõ 5 mã đầu tiên, số lượng 5 mỗi mã."));}
        sqlx::query_scalar("SELECT jsonb_build_object('product_id',p.id,'sku',p.sku,'name',p.name,'unit_cost',p.purchase_price::text,'available_quantity',coalesce(i.quantity,0)) FROM products p LEFT JOIN inventory i ON i.product_id=p.id AND i.warehouse_id=$1 WHERE p.active AND p.sku=ANY($2) ORDER BY p.sku,p.id")
            .bind(warehouse_id).bind(&sku_tokens).fetch_all(&state.pool).await?
    };
    if catalog.len()!=first_count.unwrap_or(sku_tokens.len()) {
        return Ok(clarification("Có mã sản phẩm không tồn tại, ngừng hoạt động hoặc không đủ số mã yêu cầu. Hãy kiểm tra lại danh sách sản phẩm."));
    }
    let uniform = raw_after(&input.query,&["so","luong"]).or_else(||raw_after(&input.query,&["moi","ma"]))
        .or_else(||raw_after(&input.query,&["moi","mat","hang"]));
    if words.windows(2).filter(|part|*part==["so","luong"]).count()>1 {
        return Ok(clarification("Có nhiều số lượng riêng. Ghi dạng 'SP001 2, SP002 3' hoặc sửa từng dòng trong form kiểm tra."));
    }
    let raw_words=input.query.split_whitespace().collect::<Vec<_>>();
    let mut items=Vec::new();
    for row in catalog {
        let sku=row["sku"].as_str().unwrap_or_default().to_lowercase();
        let quantity_text=uniform.or_else(||raw_words.iter().position(|word|knowledge::normalized(word)==sku).and_then(|i|raw_words.get(i+1).map(|word|word.trim_end_matches([',',';']))));
        let per_line=raw_words.iter().position(|word|knowledge::normalized(word)==sku).and_then(|i|raw_words.get(i+1)).and_then(|word|word.trim_end_matches([',',';']).parse::<i64>().ok());
        if uniform.is_some() && per_line.is_some() && quantity_text.and_then(|value|value.parse::<i64>().ok())!=per_line {
            return Ok(clarification("Số lượng chung khác số lượng bên cạnh mã sản phẩm. Hãy ghi rõ một cách để tránh lập sai phiếu."));
        }
        let quantity=quantity_text.and_then(|value|value.parse::<i64>().ok());
        let Some(quantity)=quantity.filter(|n|(1..=1_000_000_000).contains(n)) else {
            return Ok(clarification("Cần số lượng nguyên từ 1 đến 1.000.000.000. Ghi 'số lượng 5' để áp dụng cho mọi mã, hoặc 'SP001 5, SP002 3' cho từng mã."));
        };
        let mut item=row;item["quantity"]=json!(quantity);
        items.push(item);
    }
    let mut warnings=Vec::<String>::new();
    if first_count.is_some() {warnings.push("Các mã đầu tiên được chọn theo thứ tự mã sản phẩm tăng dần; kiểm tra lại danh sách trước khi xác nhận.".into());}
    let supplier_mentioned=phrase(&q,"nha cung cap") || words.iter().any(|word|code_token(word,"sup"));
    let mut supplier_id=None::<Uuid>;
    let mut supplier_name=None::<String>;
    if kind=="OUT" && supplier_mentioned {warnings.push("Nhà cung cấp chỉ áp dụng cho phiếu nhập; phiếu xuất này không gán nhà cung cấp.".into());}
    if kind=="IN" && supplier_mentioned {
        let codes=words.iter().filter(|word|code_token(word,"sup")).copied().collect::<Vec<_>>();
        let number=raw_after(&input.query,&["nha","cung","cap","so"]).and_then(|n|n.parse::<usize>().ok());
        let code=if codes.len()==1 {Some(codes[0].to_uppercase())} else if codes.is_empty() {number.map(|n|format!("SUP{n:03}"))} else {None};
        let Some(code)=code else {return Ok(clarification("Ghi một mã nhà cung cấp rõ ràng, ví dụ SUP001, hoặc chọn trong form xác nhận."));};
        let suppliers:Vec<(Uuid,String)>=sqlx::query_as("SELECT id,name FROM suppliers WHERE active AND (code=$1 OR ($2::bigint IS NOT NULL AND code=$3))")
            .bind(&code).bind(number.map(|n|n as i64)).bind(number.map(|n|format!("SUP{n:02}")).unwrap_or_default()).fetch_all(&state.pool).await?;
        if suppliers.len()!=1 {return Ok(clarification("Nhà cung cấp không tồn tại, ngừng hoạt động hoặc mã không rõ. Chọn lại nhà cung cấp."));}
        supplier_id=Some(suppliers[0].0);supplier_name=Some(suppliers[0].1.clone());
    }
    if kind=="IN" {
        if words.windows(2).filter(|part|*part==["don","gia"]).count()>1 {
            return Ok(clarification("Có nhiều đơn giá. Hãy nhập từng đơn giá trong form kiểm tra hoặc dùng một đơn giá chung cho các dòng."));
        }
        let price_text=raw_after(&input.query,&["don","gia"]);
        if let Some(price)=price_text {
            // Accept plain decimal input only; punctuation/grouping needs explicit review.
            if !price.bytes().all(|b|b.is_ascii_digit()) {
                return Ok(clarification("Đơn giá trong chat cần là số nguyên liền chữ số, ví dụ 'đơn giá 250000'. Bạn cũng có thể nhập đơn giá chính xác trong form."));
            }
            if master::price(price).is_err() {return Ok(clarification("Đơn giá không hợp lệ. Hãy kiểm tra giới hạn giá trong form."));}
            for item in &mut items {item["unit_cost"]=json!(price);}
        } else {warnings.push("Đơn giá nhập đang lấy từ giá tham khảo sản phẩm; hãy kiểm tra và sửa trong form nếu cần.".into());}
    } else {
        for item in &mut items {
            if item["available_quantity"].as_i64().unwrap_or(0)<item["quantity"].as_i64().unwrap_or(0) {
                warnings.push(format!("{} hiện không đủ tồn cho số lượng yêu cầu; phiếu xuất chỉ được duyệt khi đủ hàng.",item["sku"].as_str().unwrap_or_default()));
            }
            item["unit_cost"]=json!("0");
        }
    }
    tools::authorized_actor(state,actor).await?;
    Ok(json!({"status":"SUPPORTED","answer":"Đã chuẩn bị thông tin, chưa tạo phiếu. Bấm Kiểm tra phiếu, kiểm tra ngày nghiệp vụ, kho, sản phẩm và số lượng rồi xác nhận gửi phê duyệt.",
        "transaction_proposal":{"kind":kind,"warehouse_id":warehouse_id,"warehouse_code":warehouse["code"],"warehouse_name":warehouse["name"],"supplier_id":supplier_id,"supplier_name":supplier_name,"items":items,"warnings":warnings,"requires_confirmation":true}}))
}
