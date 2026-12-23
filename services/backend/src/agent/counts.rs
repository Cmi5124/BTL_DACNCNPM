use super::{ToolResult, phrase};
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Count {
    Types,
    Categories,
    Codes,
    Units,
    Products,
    Alerts,
    OutOfStock,
}

impl Count {
    pub(super) fn parse(q: &str) -> Option<Self> {
        let has = |terms: &[&str]| terms.iter().any(|term| phrase(q, term));
        if !has(&[
            "bao nhieu",
            "may loai",
            "may ma",
            "may mat hang",
            "may san pham",
            "may nhom",
            "may sku",
            "may sp",
            "may don vi",
            "so luong",
            "tong so",
            "dem so",
            "dem xem",
        ]) || has(&[
            "nhap",
            "xuat",
            "ban chay",
            "da ban",
            "gia tri",
            "gia von",
            "tien",
            "bo sung",
            "tren muc",
            "dinh muc",
            "can mua",
            "phieu",
            "vi tri",
            "suc chua",
            "lich su",
            "trong ky",
            "so sanh",
            "theo nhom",
            "danh sach",
            "liet ke",
            "top",
            "nhieu nhat",
            "tung",
            "moi kho",
            "bao cao",
            "la gi",
        ]) {
            return None;
        }
        let products = has(&["san pham", "mat hang", "sp", "hang hoa"]);
        let codes = has(&["sku", "ma hang", "ma san pham", "ma sp", "mat hang"]);
        let units = phrase(q, "don vi hang")
            || ((products || phrase(q, "ton kho")) && has(&["don vi", "chiec"]));
        if has(&[
            "thieu", "sap het", "du thua", "ton thap", "ton cao", "duoi muc", "qua muc",
        ]) {
            return ((products || codes) && !units && !has(&["nhom", "danh muc"]))
                .then_some(Self::Alerts);
        }
        if phrase(q, "het hang") {
            return ((products || codes) && !units && !has(&["nhom", "danh muc"]))
                .then_some(Self::OutOfStock);
        }
        if has(&["nhom san pham", "nhom hang", "nhom sp", "danh muc"])
            && !has(&[
                "thuoc nhom",
                "trong nhom",
                "thuoc danh muc",
                "trong danh muc",
            ])
        {
            Some(Self::Categories)
        } else if products && phrase(q, "loai") {
            Some(Self::Types)
        } else if codes && !units {
            Some(Self::Codes)
        } else if units && !codes {
            Some(Self::Units)
        } else if products
            || codes
            || has(&[
                "ton kho con bao nhieu",
                "ton kho bao nhieu",
                "ton kho la bao nhieu",
            ])
        {
            Some(Self::Products)
        } else {
            None
        }
    }

    pub(super) fn basis(self) -> &'static str {
        match self {
            Self::Types => "SKUS_AND_CATEGORIES",
            Self::Categories => "CATEGORIES",
            Self::Codes => "SKUS",
            Self::Units => "UNITS",
            Self::Products => "UNITS_AND_SKUS",
            Self::Alerts => "ALERT_SKUS",
            Self::OutOfStock => "OUT_OF_STOCK_SKUS",
        }
    }

    pub(super) fn guidance(self) -> &'static str {
        match self {
            Self::Types | Self::Categories => {
                "Một nhóm hàng có thể gồm nhiều mã sản phẩm khác nhau."
            }
            Self::Codes | Self::OutOfStock => {
                "Mỗi mã sản phẩm chỉ được tính một lần dù xuất hiện ở nhiều vị trí."
            }
            Self::Units => "Tổng số đơn vị hàng trong phạm vi đã chọn là lượng tồn kho.",
            Self::Products => {
                "Số mã sản phẩm khác với số đơn vị hàng đang tồn trong các kho được cấp quyền."
            }
            Self::Alerts => "Một mã sản phẩm có thể xuất hiện ở nhiều vị trí trong kho.",
        }
    }

    pub(super) fn answer(self, results: &[ToolResult], in_stock: bool) -> Option<String> {
        let [source] = results else { return None };
        if source.authority != "LIVE_DATABASE" || !source.scope["sku"].is_null() {
            return None;
        }
        let metrics = &source.data["metrics"];
        if self == Self::Alerts && source.tool == "get_inventory_alerts" {
            let label = alert_condition(source)?;
            let total = number(metrics["alert_skus"].as_u64()?);
            return Some(format!("Có {total} mã sản phẩm {label}."));
        }
        if source.tool != "get_inventory_summary" || source.partial {
            return None;
        }
        let skus = number(
            metrics[if in_stock {
                "stocked_skus"
            } else {
                "total_skus"
            }]
            .as_u64()?,
        );
        let units = number(metrics["current_quantity"].as_u64()?);
        let groups = || {
            metrics[if in_stock {
                "stocked_categories"
            } else {
                "total_categories"
            }]
            .as_u64()
            .map(number)
        };
        let scope = if in_stock {
            "đang còn hàng"
        } else {
            "được theo dõi"
        };
        Some(match self {
            Self::OutOfStock => {
                let empty = metrics["total_skus"]
                    .as_u64()?
                    .checked_sub(metrics["stocked_skus"].as_u64()?)?;
                format!(
                    "Có {} mã sản phẩm đã hết hàng trong phạm vi đang chọn.",
                    number(empty)
                )
            }
            Self::Types => format!(
                "Có {skus} mã sản phẩm (SKU) {scope}, thuộc {} nhóm hàng.",
                groups()?
            ),
            Self::Categories => format!("Có {} nhóm hàng {scope}.", groups()?),
            Self::Codes => format!("Có {skus} mã sản phẩm (SKU) {scope}."),
            Self::Units => format!("Hiện còn {units} đơn vị hàng."),
            Self::Products => {
                format!("Hiện còn {units} đơn vị hàng. Có {skus} mã sản phẩm (SKU) {scope}.")
            }
            Self::Alerts => return None,
        })
    }
}

fn alert_condition(source: &ToolResult) -> Option<&'static str> {
    match source.scope["status"].as_str()? {
        "LOW_STOCK" => Some("dưới mức tồn tối thiểu"),
        "OVERSTOCK" => Some("vượt mức tồn tối đa"),
        _ => None,
    }
}

pub(super) fn alert_list(results: &[ToolResult]) -> Option<String> {
    let [source] = results else { return None };
    if source.tool != "get_inventory_alerts" || source.authority != "LIVE_DATABASE" {
        return None;
    }
    let condition = alert_condition(source)?;
    let positions = &source.data["positions"];
    let shown = number(positions["returned"].as_u64()?);
    let total = number(positions["total"].as_u64()?);
    Some(format!(
        "Đang hiển thị {shown} trong {total} vị trí {condition}."
    ))
}

fn number(value: u64) -> String {
    let mut text = value.to_string();
    for index in (1..text.len()).rev().skip(2).step_by(3) {
        text.insert(index, '.');
    }
    text
}

pub(super) fn add_breakdown(metrics: &mut Value, inventory: &[Value]) {
    // Use the same filtered snapshot as the totals, before any UI pagination.
    if metrics["inventory_positions"].as_u64() != Some(inventory.len() as u64) {
        return;
    }
    let mut categories = HashSet::new();
    let mut stocked_categories = HashSet::new();
    let mut stocked_skus = HashSet::new();
    for row in inventory {
        let (Some(group), Some(product), Some(qty)) = (
            row["category_id"].as_str(),
            row["product_id"].as_str(),
            row["quantity"].as_u64(),
        ) else {
            return;
        };
        categories.insert(group);
        if qty > 0 {
            stocked_categories.insert(group);
            stocked_skus.insert(product);
        }
    }
    metrics["total_categories"] = json!(categories.len());
    metrics["stocked_categories"] = json!(stocked_categories.len());
    metrics["stocked_skus"] = json!(stocked_skus.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::knowledge::normalized;

    #[test]
    fn recognizes_the_measure_and_avoids_other_intents() {
        for (query, expected) in [
            ("có bao nhiêu loại sản phẩm", Count::Types),
            ("Hiện tại có bao nhiêu sản phẩm?", Count::Products),
            ("kho co may loai sp?", Count::Types),
            ("Có mấy mã hàng còn hàng?", Count::Codes),
            ("Số lượng mã sản phẩm tại WH001", Count::Codes),
            ("kho có bao nhiêu nhóm hàng?", Count::Categories),
            ("Tổng số SKU", Count::Codes),
            ("Có bao nhiêu đơn vị hàng?", Count::Units),
            ("Bao nhiêu sản phẩm thiếu hàng?", Count::Alerts),
            ("Kho có bao nhiêu mã hàng đã hết hàng?", Count::OutOfStock),
        ] {
            assert_eq!(Count::parse(&normalized(query)), Some(expected), "{query}");
        }
        for query in [
            "Có bao nhiêu hành tinh?",
            "Số lượng sản phẩm đã xuất",
            "Liệt kê sản phẩm thiếu hàng",
            "SKU là gì?",
            "Giá trị tồn kho bao nhiêu?",
            "Có bao nhiêu phiếu nhập?",
            "Top sản phẩm bán chạy",
            "Bao nhiêu sản phẩm cần bổ sung?",
            "Có bao nhiêu người?",
            "Tồn kho có bao nhiêu nhà cung cấp?",
        ] {
            assert_eq!(Count::parse(&normalized(query)), None, "{query}");
        }
    }

    #[test]
    fn counts_distinct_ids_and_never_extrapolates_from_partial_rows() {
        let rows = [
            json!({"category_id":"a","product_id":"x","quantity":3}),
            json!({"category_id":"a","product_id":"x","quantity":4}),
            json!({"category_id":"b","product_id":"y","quantity":0}),
        ];
        let mut metrics = json!({"inventory_positions":3,"total_skus":2,"current_quantity":7});
        add_breakdown(&mut metrics, &rows[..2]);
        assert!(metrics.get("total_categories").is_none());
        add_breakdown(&mut metrics, &rows);
        assert_eq!(metrics["total_categories"], 2);
        assert_eq!(metrics["stocked_skus"], 1);
        assert_eq!(metrics["stocked_categories"], 1);
        let mut empty = json!({"inventory_positions":0});
        add_breakdown(&mut empty, &[]);
        assert_eq!(empty["total_categories"], 0);
    }

    #[test]
    fn only_complete_verified_counts_can_replace_the_summary() {
        let mut source = ToolResult {
            tool: "get_inventory_summary".into(),
            authority: "LIVE_DATABASE".into(),
            scope: json!({}),
            partial: false,
            source: "test".into(),
            as_of: Value::Null,
            data: json!({"metrics":{"total_skus":48,"total_categories":4,"current_quantity":4812,
                "stocked_skus":47,"stocked_categories":3}}),
        };
        let render =
            |kind: Count, result: &ToolResult| kind.answer(std::slice::from_ref(result), false);
        assert_eq!(
            render(Count::Types, &source).unwrap(),
            "Có 48 mã sản phẩm (SKU) được theo dõi, thuộc 4 nhóm hàng."
        );
        assert_eq!(
            render(Count::Products, &source).unwrap(),
            "Hiện còn 4.812 đơn vị hàng. Có 48 mã sản phẩm (SKU) được theo dõi."
        );
        assert_eq!(
            render(Count::OutOfStock, &source).unwrap(),
            "Có 1 mã sản phẩm đã hết hàng trong phạm vi đang chọn."
        );
        assert_eq!(
            Count::Codes
                .answer(std::slice::from_ref(&source), true)
                .unwrap(),
            "Có 47 mã sản phẩm (SKU) đang còn hàng."
        );
        assert!(
            Count::Products
                .answer(&[source.clone(), source.clone()], false)
                .is_none()
        );
        source.partial = true;
        assert!(render(Count::Units, &source).is_none());
        source.partial = false;
        source.scope = json!({"sku":"SP001"});
        assert!(render(Count::Products, &source).is_none());
        source.scope = json!({});
        source.authority = "VERSIONED_KNOWLEDGE".into();
        assert!(render(Count::Products, &source).is_none());
        source.authority = "LIVE_DATABASE".into();
        source.data["metrics"]["current_quantity"] = json!(-1);
        assert!(render(Count::Products, &source).is_none());
        assert_eq!(number(0), "0");
        assert_eq!(number(999), "999");
        assert_eq!(number(1_000_000), "1.000.000");
    }
}
