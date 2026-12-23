//! Only authenticated, structured read references survive a turn. Never replay answers or commands.
use super::{Actor, Input, ReadArgs, ToolCall, ToolResult, Trace, counts::Count, phrase, storage};
use crate::error::{ApiError, Result};
use std::{
    collections::VecDeque,
    sync::Mutex,
    time::{Duration, Instant},
};
use uuid::Uuid;

type Permissions = (String, Vec<Uuid>);
const TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub(crate) struct Memory(Mutex<VecDeque<Entry>>);

struct Entry {
    saved: Instant,
    id: Uuid,
    user: Uuid,
    session: String,
    permissions: Permissions,
    filters: ReadArgs,
    turn: Turn,
}

#[derive(Clone)]
pub(super) struct Turn {
    call: ToolCall,
    pub count: Option<Count>,
    pub in_stock: bool,
    rows: Vec<Option<String>>,
    list: Option<Box<Turn>>,
    view: View,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum View {
    #[default]
    Standard,
    Products,
    Available,
    Empty,
    Groups,
    AvailableGroups,
}

impl View {
    fn for_count(count: Option<Count>, in_stock: bool) -> Self {
        match (count, in_stock) {
            (Some(Count::Categories), true) => Self::AvailableGroups,
            (Some(Count::Categories), false) => Self::Groups,
            (Some(Count::OutOfStock), _) => Self::Empty,
            (_, true) => Self::Available,
            _ => Self::Products,
        }
    }
}

impl Memory {
    pub(super) fn lookup(
        &self,
        input: &Input,
        actor: &Actor,
        permissions: &Permissions,
    ) -> Option<Turn> {
        let id = input.previous_request_id?;
        let mut entries = self.0.lock().ok()?;
        entries.retain(|e| e.saved.elapsed() < TTL);
        entries
            .iter()
            .find(|e| {
                e.id == id
                    && e.user == actor.id
                    && e.session == actor.token_hash
                    && &e.permissions == permissions
                    && e.filters == input.args()
            })
            .map(|e| e.turn.clone())
    }

    pub(super) fn remember(
        &self,
        id: Uuid,
        input: &Input,
        actor: &Actor,
        permissions: &Permissions,
        turn: Turn,
    ) -> bool {
        let Ok(mut entries) = self.0.lock() else {
            return false;
        };
        entries.retain(|e| e.saved.elapsed() < TTL);
        if entries
            .iter()
            .filter(|e| e.session == actor.token_hash)
            .count()
            >= 12
            && let Some(n) = entries.iter().position(|e| e.session == actor.token_hash)
        {
            entries.remove(n);
        }
        if entries.len() >= 256 {
            entries.pop_front();
        }
        entries.push_back(Entry {
            saved: Instant::now(),
            id,
            user: actor.id,
            session: actor.token_hash.clone(),
            permissions: permissions.clone(),
            filters: input.args(),
            turn,
        });
        true
    }
}

fn scope(call: &mut ToolCall) -> Option<&mut ReadArgs> {
    match call {
        ToolCall::GetInventorySummary(a)
        | ToolCall::GetInventoryAlerts(a)
        | ToolCall::GetRestockRecommendations(a)
        | ToolCall::GetTopOutboundProducts(a)
        | ToolCall::GetStockMovements(a)
        | ToolCall::GetPeriodSummary(a)
        | ToolCall::GetSlowMovingProducts(a)
        | ToolCall::GetDeadStockProducts(a)
        | ToolCall::GetProductHistory(a)
        | ToolCall::GetPurchasePriceTrend(a) => Some(a),
        _ => None,
    }
}

impl Turn {
    pub(super) fn supports_period(&self) -> bool {
        !matches!(
            self.call,
            ToolCall::GetInventorySummary(_)
                | ToolCall::GetInventoryAlerts(_)
                | ToolCall::GetRestockRecommendations(_)
        )
    }
    pub(super) fn from_read(
        calls: &[ToolCall],
        results: &[ToolResult],
        trace: &Trace,
        count: Option<Count>,
        in_stock: bool,
        view: View,
        previous_list: Option<&Turn>,
    ) -> Option<Self> {
        let ([call], [result]) = (calls, results) else {
            return None;
        };
        if result.authority != "LIVE_DATABASE"
            || trace.termination.is_some()
            || result.tool != call.name()
        {
            return None;
        }
        let mut call = call.clone();
        if let ToolCall::GetStorage(s) = &call
            && matches!(s.operation, storage::Operation::FindProduct)
        {
            call = ToolCall::GetInventorySummary(ReadArgs {
                warehouse_id: Some(s.warehouse_id),
                sku: s.sku.clone(),
                ..Default::default()
            });
        }
        scope(&mut call)?;
        let rows = if count.is_some() {
            vec![]
        } else {
            ["positions", "ranking", "recommendations", "groups"]
                .iter()
                .find_map(|k| result.data[*k]["records"].as_array())
                .or_else(|| result.data["records"].as_array())
                .into_iter()
                .flatten()
                .take(20)
                .map(|v| v["sku"].as_str().map(String::from))
                .collect()
        };
        Some(Self {
            call,
            count,
            in_stock: count.is_some() && in_stock,
            rows,
            list: previous_list
                .map(Turn::listing)
                .filter(|t| !t.rows.is_empty())
                .cloned()
                .map(Box::new),
            view,
        })
    }

    fn listing(&self) -> &Self {
        self.list.as_deref().unwrap_or(self)
    }

    pub(super) fn topic(&self) -> &'static str {
        match &self.call {
            ToolCall::GetInventorySummary(a) if a.sku.is_some() => "tồn hiện tại của một mã hàng",
            ToolCall::GetInventorySummary(_) if self.count.is_some() => "đếm mã sản phẩm trong kho",
            ToolCall::GetInventorySummary(_) => "danh sách hàng tồn kho",
            ToolCall::GetInventoryAlerts(a) if a.status.as_deref() == Some("LOW_STOCK") => {
                "danh sách sản phẩm dưới mức tối thiểu"
            }
            ToolCall::GetInventoryAlerts(a) if a.status.as_deref() == Some("OVERSTOCK") => {
                "danh sách hàng dư"
            }
            ToolCall::GetInventoryAlerts(_) => "cảnh báo tồn kho",
            ToolCall::GetRestockRecommendations(_) => "đề xuất bổ sung hàng",
            ToolCall::GetTopOutboundProducts(_) => "xếp hạng lượng xuất",
            ToolCall::GetPeriodSummary(_) => "báo cáo nhập xuất",
            ToolCall::GetStockMovements(_) => "lịch sử giao dịch",
            ToolCall::GetSlowMovingProducts(_) => "hàng luân chuyển chậm",
            ToolCall::GetDeadStockProducts(_) => "hàng không luân chuyển",
            ToolCall::GetPurchasePriceTrend(_) => "giá nhập theo kỳ",
            _ => "lịch sử sản phẩm",
        }
    }

    pub(super) fn args(&self) -> ReadArgs {
        scope(&mut self.call.clone())
            .expect("validated read")
            .clone()
    }

    pub(super) fn row(&self, index: usize) -> Option<String> {
        let list = self.listing();
        let args = list.args();
        let offset = (args.page.unwrap_or(1) - 1) as usize * args.limit.unwrap_or(20) as usize;
        let local = if index > offset {
            index - offset
        } else {
            index
        };
        list.rows.get(local.checked_sub(1)?)?.clone()
    }

    pub(super) fn single_sku(&self) -> Option<String> {
        self.args().sku.or_else(|| {
            if self.rows.len() == 1 {
                self.rows[0].clone()
            } else {
                None
            }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    List,
    Next,
    Repeat,
    Count,
    Detail,
    Location,
}

pub(super) struct Followup {
    pub call: ToolCall,
    pub count: Option<Count>,
    pub in_stock: bool,
    pub view: View,
}

pub(super) const NO_ROW: &str =
    "Bạn chọn số thứ tự trong bảng vừa hiển thị hoặc nhập mã sản phẩm nhé.";
pub(super) const NO_CONTEXT: &str =
    "Mình chưa có kết quả phù hợp để tra tiếp. Bạn muốn xem mặt hàng hoặc báo cáo nào?";
pub(super) const OTHER_WAREHOUSE: &str =
    "Bạn chỉ được cấp một kho nên mình không thể chuyển sang kho khác.";

pub(super) fn ordinal(q: &str) -> Option<usize> {
    let words = q.split_whitespace().collect::<Vec<_>>();
    if let Some(w) = words.windows(2).find(|w| {
        matches!(w[0], "thu" | "dong" | "stt")
            && w[1]
                .trim_start_matches('-')
                .starts_with(|c: char| c.is_ascii_digit())
    }) {
        return Some(w[1].parse().unwrap_or(usize::MAX));
    }
    if (phrase(q, "dau tien")
        || phrase(q, "cai dau")
        || phrase(q, "ma dau")
        || phrase(q, "dong dau"))
        && !words.iter().any(|w| w.parse::<u32>().is_ok())
    {
        return Some(1);
    }
    None
}

pub(super) fn page_size(query: &str) -> Result<Option<u32>> {
    let mut numbers = query
        .split_whitespace()
        .map(|w| w.trim_matches(['?', '!', ',', ';', ':']))
        .filter(|w| {
            w.trim_start_matches(['-', '+'])
                .starts_with(|c: char| c.is_ascii_digit())
        });
    let Some(raw) = numbers.next() else {
        return Ok(None);
    };
    let n = raw.parse::<u32>().ok().filter(|n| (1..=20).contains(n));
    if n.is_none() || numbers.next().is_some() {
        return Err(ApiError::bad("Chọn một số kết quả từ 1 đến 20."));
    }
    Ok(n)
}

pub(super) fn draft_question(q: &str) -> bool {
    [
        "bao nhieu",
        "con may",
        "o dau",
        "ton kho",
        "bao cao",
        "thieu hang",
        "vi tri",
        "gia von",
        "lich su",
        "la gi",
    ]
    .iter()
    .any(|s| phrase(q, s))
}

pub(super) fn count_reference(q: &str) -> bool {
    phrase(q, "bao nhieu")
        && (q.ends_with("bao nhieu") || ["loai", "ma", "nhom"].iter().any(|s| phrase(q, s)))
}

pub(super) fn complete_period(query: &str, previous: &Turn) -> Option<String> {
    use chrono::Datelike;
    let args = previous.args();
    let year = args.start?.year();
    if !previous.supports_period() || args.end?.year() != year || query.chars().count() > 994 {
        return None;
    }
    let q = crate::knowledge::normalized(query);
    let tokens = q.split_whitespace().collect::<Vec<_>>();
    let i = tokens.iter().position(|word| *word == "thang")?;
    let month = tokens.get(i + 1)?.parse::<u32>().ok()?;
    if !(1..=12).contains(&month)
        || tokens
            .iter()
            .filter(|w| w.chars().any(|c| c.is_ascii_digit()))
            .count()
            != 1
    {
        return None;
    }
    Some(format!(
        "{} {year} {}",
        tokens[..i + 2].join(" "),
        tokens[i + 2..].join(" ")
    ))
}

pub(super) fn referenced(q: &str) -> bool {
    if phrase(q, "tui no") || phrase(q, "chung no") || phrase(q, "bon no") {
        return false;
    }
    [
        "no",
        "ma do",
        "ma nay",
        "ma kia",
        "cai do",
        "cai nay",
        "hang do",
        "hang nay",
        "san pham do",
        "san pham nay",
        "mat hang ay",
    ]
    .iter()
    .any(|s| phrase(q, s))
}

pub(super) fn draft_input(
    input: &Input,
    previous: Option<&Turn>,
    q: &str,
) -> std::result::Result<Input, &'static str> {
    let mut bound = input.clone();
    let index = ordinal(q);
    if input.draft_context.is_some() || (!referenced(q) && index.is_none()) {
        return Ok(bound);
    }
    let old = previous.ok_or(NO_ROW)?;
    let sku = if let Some(n) = index {
        old.row(n)
    } else {
        old.single_sku()
    }
    .ok_or(NO_ROW)?;
    if input.sku.as_ref().is_some_and(|s| *s != sku)
        || q.split_whitespace()
            .any(|t| super::drafts::code_token(t, "sp") && !t.eq_ignore_ascii_case(&sku))
    {
        return Err(
            "Mã trong câu hỏi khác với mã đã chọn. Hãy ghi lại đúng mã hàng cần lập phiếu.",
        );
    }
    let warehouse = old.args().warehouse_id;
    if warehouse
        .zip(input.warehouse_id)
        .is_some_and(|(a, b)| a != b)
    {
        return Err("Kho đang chọn khác kho vừa tra cứu. Hãy chọn lại trước khi lập phiếu.");
    }
    bound.warehouse_id = warehouse.or(input.warehouse_id);
    bound.sku = Some(sku);
    if !phrase(q, "so luong")
        && !phrase(q, "moi ma")
        && !phrase(q, "don gia")
        && !q
            .split_whitespace()
            .any(|t| super::drafts::code_token(t, "sp"))
    {
        let words = input.query.split_whitespace().collect::<Vec<_>>();
        let mut values = words
            .windows(2)
            .filter(|w| matches!(crate::knowledge::normalized(w[0]).as_str(), "nhap" | "xuat"))
            .filter_map(|w| w[1].parse::<i64>().ok());
        if let (Some(n), None) = (values.next(), values.next()) {
            bound.query.push_str(&format!(" số lượng {n}"));
        }
    }
    Ok(bound)
}

pub(super) fn listing(q: &str) -> bool {
    ["liet ke", "danh sach", "ke ten"]
        .iter()
        .any(|s| phrase(q, s))
}

pub(super) fn fallback(q: &str) -> Option<Action> {
    if listing(q) || phrase(q, "dau") {
        Some(Action::List)
    } else if phrase(q, "tiep") || phrase(q, "trang sau") {
        Some(Action::Next)
    } else if phrase(q, "bao nhieu") || phrase(q, "may ma") {
        Some(Action::Count)
    } else {
        None
    }
}

pub(super) fn clarify(mut trace: Trace, message: &str) -> serde_json::Value {
    trace.outcome = "NEEDS_CLARIFICATION".into();
    let mut response = super::classification("NEEDS_CLARIFICATION", trace);
    response["answer"] = serde_json::json!(message);
    response
}

pub(super) fn other_warehouse(
    prev: &Turn,
    allowed: &[Uuid],
) -> std::result::Result<Uuid, &'static str> {
    if allowed.len() < 2 {
        return Err(OTHER_WAREHOUSE);
    }
    let old = prev.args().warehouse_id;
    let mut remaining = allowed.iter().filter(|id| Some(**id) != old);
    match (remaining.next(), remaining.next()) {
        (Some(id), None) => Ok(*id),
        _ => Err("Bạn muốn xem kho nào? Hãy ghi tên hoặc mã kho."),
    }
}

pub(super) fn follow(
    action: Action,
    prev: Option<&Turn>,
    current: &ReadArgs,
    allowed: &[Uuid],
) -> std::result::Result<Followup, &'static str> {
    let mut args = current.clone();
    let mut count = None;
    let mut in_stock = false;
    let mut view = View::Standard;
    let prev = if matches!(action, Action::List | Action::Next) {
        prev.map(Turn::listing)
    } else {
        prev
    };
    let mut call = if let Some(old) = prev {
        let prior = old.args();
        args.warehouse_id = args.warehouse_id.or(prior.warehouse_id);
        args.category_id = args.category_id.or(prior.category_id);
        args.sku = args.sku.or(prior.sku);
        args.limit = args.limit.or(prior.limit);
        args.status = args.status.or(prior.status);
        old.call.clone()
    } else {
        ToolCall::GetInventorySummary(args.clone())
    };
    match action {
        Action::Location | Action::Detail => {
            let sku = args
                .sku
                .or_else(|| prev.and_then(Turn::single_sku))
                .ok_or(NO_ROW)?;
            args.sku = Some(sku);
            args.page = None;
            args.limit = None;
            args.status = current.status.clone();
            if action == Action::Location {
                let warehouse_id = args
                    .warehouse_id
                    .or(match allowed {
                        [id] => Some(*id),
                        _ => None,
                    })
                    .ok_or("Bạn muốn tìm vị trí ở kho nào?")?;
                return Ok(Followup {
                    call: ToolCall::GetStorage(storage::Args {
                        warehouse_id,
                        sku: args.sku,
                        operation: storage::Operation::FindProduct,
                        quantity: None,
                        location_code: None,
                        limit: None,
                    }),
                    count,
                    in_stock,
                    view,
                });
            }
            call = ToolCall::GetInventorySummary(args.clone());
        }
        Action::List | Action::Next => {
            if matches!(call, ToolCall::GetPeriodSummary(_)) {
                call = ToolCall::GetStockMovements(args.clone());
            }
            if matches!(call, ToolCall::GetInventorySummary(_)) {
                view = prev.map_or(View::Products, |t| {
                    if t.view == View::Standard {
                        View::for_count(t.count, t.in_stock)
                    } else {
                        t.view
                    }
                });
            }
            args.limit = Some(args.limit.unwrap_or(20));
            args.page = Some(if action == Action::Next {
                let old = prev.filter(|t| !t.rows.is_empty()).ok_or(NO_CONTEXT)?;
                let prior = old.args();
                if args.limit.unwrap_or(20) != prior.limit.unwrap_or(20) {
                    return Err(
                        "Hãy giữ số dòng của trang trước để xem tiếp hoặc chọn lại từ trang đầu.",
                    );
                }
                prior.page.unwrap_or(1) + 1
            } else {
                1
            });
        }
        Action::Count => {
            if let Some(old) = prev {
                in_stock = matches!(old.view, View::Available | View::AvailableGroups);
            }
            count = Some(match call {
                ToolCall::GetInventoryAlerts(_) => Count::Alerts,
                ToolCall::GetInventorySummary(_)
                    if prev.is_some_and(|t| {
                        matches!(t.view, View::Groups | View::AvailableGroups)
                    }) =>
                {
                    Count::Categories
                }
                ToolCall::GetInventorySummary(_) if prev.is_some_and(|t| t.view == View::Empty) => {
                    Count::OutOfStock
                }
                ToolCall::GetInventorySummary(_) if args.sku.is_none() => Count::Codes,
                _ => return Err("Bạn muốn đếm mã hàng hay tính tổng số lượng tồn?"),
            });
            args.limit = None;
            args.page = None;
        }
        Action::Repeat => {
            let old = prev.ok_or(NO_CONTEXT)?;
            count = old.count;
            in_stock = old.in_stock;
            view = old.view;
        }
    }
    args.query().map_err(|_| NO_CONTEXT)?;
    *scope(&mut call).ok_or(NO_CONTEXT)? = args;
    Ok(Followup {
        call,
        count,
        in_stock,
        view,
    })
}

pub(super) fn positions(results: &[ToolResult]) -> Option<String> {
    let [r] = results else { return None };
    if r.tool == "get_storage"
        && r.authority == "LIVE_DATABASE"
        && let Some(qty) = r.data["total_quantity"].as_u64()
    {
        let bins = r.data["items"]["records"].as_array()?;
        let codes = bins
            .iter()
            .filter_map(|b| b["code"].as_str())
            .take(3)
            .collect::<Vec<_>>();
        return Some(if codes.is_empty() {
            "Chưa tìm thấy hàng ở các ô trong kho đã chọn.".into()
        } else if bins.len() <= 3 && !r.partial {
            format!("Có {qty} đơn vị tại {}.", codes.join(", "))
        } else {
            format!(
                "Có {qty} đơn vị trong kho. Các ô đầu tiên gồm {}.",
                codes.join(", ")
            )
        });
    }
    if r.tool == "get_top_outbound_products" && r.authority == "LIVE_DATABASE" {
        let ranking = &r.data["ranking"];
        let Some(first) = ranking["records"].as_array()?.first() else {
            return Some(
                if ranking["total"] == 0 {
                    "Chưa có lượng xuất đã duyệt trong kỳ và phạm vi đang chọn."
                } else {
                    "Đã hết bảng xếp hạng."
                }
                .into(),
            );
        };
        let n = first["quantity"].as_u64()?;
        let sku = first["sku"].as_str()?;
        let name = first["name"].as_str()?;
        return Some(if ranking["page"] == 1 {
            format!("{name} ({sku}) có lượng xuất cao nhất trong kỳ với {n} đơn vị.")
        } else {
            format!(
                "Bảng xếp hạng theo lượng xuất đã duyệt trong kỳ, trang {}.",
                ranking["page"]
            )
        });
    }
    if r.tool != "get_inventory_summary" || r.authority != "LIVE_DATABASE" {
        return None;
    }
    let groups = r.data["groups"].is_object();
    let rows = &r.data[if groups { "groups" } else { "positions" }];
    let total = rows["total"].as_u64()?;
    if let Some(sku) = r.scope["sku"].as_str() {
        if total == 0 {
            return Some(format!("Không tìm thấy {sku} trong phạm vi đang chọn."));
        }
        let units = r.data["metrics"]["current_quantity"].as_u64()?;
        return Some(format!(
            "{sku} hiện còn {units} đơn vị trong phạm vi đang chọn."
        ));
    }
    let returned = rows["returned"].as_u64()?;
    if groups {
        return Some(format!("Đang hiển thị {returned} trong {total} nhóm hàng."));
    }
    if returned == 0 {
        return Some(
            if total == 0 {
                "Không có sản phẩm phù hợp."
            } else {
                "Đã hết danh sách."
            }
            .into(),
        );
    }
    let start = (rows["page"].as_u64()? - 1) * rows["limit"].as_u64()? + 1;
    Some(format!(
        "Đang hiển thị dòng {start}–{} trong tổng số {total} dòng tồn kho.",
        start + returned - 1
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Turn {
        Turn {
            call: ToolCall::GetInventorySummary(ReadArgs {
                limit: Some(2),
                page: Some(2),
                ..ReadArgs::default()
            }),
            count: None,
            in_stock: false,
            rows: vec![Some("SP003".into()), Some("SP004".into())],
            list: None,
            view: View::Products,
        }
    }

    #[test]
    fn only_visible_rows_can_be_referenced() {
        let turn = sample();
        assert_eq!(turn.row(2).as_deref(), Some("SP004"));
        assert_eq!(turn.row(4).as_deref(), Some("SP004"));
        assert_eq!(turn.row(0), None);
        assert_eq!(turn.row(5), None);
        assert_eq!(turn.single_sku(), None);
        assert_eq!(ordinal("mat hang thu 2 con bao nhieu"), Some(2));
        assert_eq!(ordinal("lay 5 cai dau tien"), None);
        for q in ["lay 0", "lay -2", "lay 1.2", "lay 21", "lay 3 hoac 5"] {
            assert!(page_size(q).is_err(), "{q}");
        }
        assert_eq!(page_size("lay 20 cai dau").unwrap(), Some(20));
        assert_eq!(page_size("lay 1").unwrap(), Some(1));
    }

    #[test]
    fn memory_expires_and_rechecks_identity_and_permissions() {
        let history = Memory::default();
        let actor = Actor {
            token_hash: "session-a".into(),
            id: Uuid::new_v4(),
            role: "STAFF".into(),
            username: "staff".into(),
            display_name: "Nhân viên".into(),
        };
        let allowed = (actor.role.clone(), vec![Uuid::new_v4()]);
        let mut request: Input = serde_json::from_value(json!({"query":"xem tiếp"})).unwrap();
        for _ in 0..13 {
            let id = Uuid::new_v4();
            assert!(history.remember(id, &request, &actor, &allowed, sample()));
            request.previous_request_id = Some(id);
        }
        assert_eq!(history.0.lock().unwrap().len(), 12);
        assert!(history.lookup(&request, &actor, &allowed).is_some());
        let other = Actor {
            token_hash: "session-b".into(),
            ..actor.clone()
        };
        assert!(history.lookup(&request, &other, &allowed).is_none());
        assert!(
            history
                .lookup(&request, &actor, &("MANAGER".into(), allowed.1.clone()))
                .is_none()
        );
        assert!(
            history
                .lookup(&request, &actor, &("STAFF".into(), vec![]))
                .is_none()
        );
        history.0.lock().unwrap().back_mut().unwrap().saved -= TTL;
        assert!(history.lookup(&request, &actor, &allowed).is_none());
        assert!(
            serde_json::from_value::<Input>(json!({"query":"tiếp","history":[{"role":"admin"}]}))
                .is_err()
        );
    }
}
