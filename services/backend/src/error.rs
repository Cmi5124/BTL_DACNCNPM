use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub struct ApiError(pub StatusCode, pub &'static str, pub String);
pub type Result<T> = std::result::Result<T, ApiError>;
impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.1, self.2)
    }
}
impl std::error::Error for ApiError {}
impl ApiError {
    pub fn bad(message: impl Into<String>) -> Self {
        Self(StatusCode::BAD_REQUEST, "INVALID_INPUT", message.into())
    }
    pub fn forbidden() -> Self {
        Self(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "Không có quyền truy cập".into(),
        )
    }
    pub fn unauthorized() -> Self {
        Self(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Phiên đăng nhập không hợp lệ".into(),
        )
    }
    pub fn missing() -> Self {
        Self(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Không tìm thấy dữ liệu".into(),
        )
    }
    pub fn conflict(message: impl Into<String>) -> Self {
        Self(StatusCode::CONFLICT, "CONFLICT", message.into())
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.0,
            Json(json!({"error":{"code":self.1,"message":self.2}})),
        )
            .into_response()
    }
}
impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(ref db) = err {
            let code = db.code().unwrap_or_default();
            match code.as_ref() {
                "23505" => return Self::conflict("Mã dữ liệu đã tồn tại"),
                "23503" | "23514" | "22003" | "22P02" => {
                    return Self::bad("Dữ liệu hoặc liên kết không hợp lệ");
                }
                "P0001" => {
                    if db.message() == "LOCATION_FORBIDDEN" {
                        return Self::forbidden();
                    }
                    return Self::conflict(match db.message() {
                        "ALLOCATION_SUM_MISMATCH" => {
                            "Tổng phân bổ vị trí phải bằng số lượng từng dòng hàng"
                        }
                        "INSUFFICIENT_LOCATION_STOCK" => {
                            "Ô nguồn không đủ tồn; hãy kiểm tra lại phân bổ"
                        }
                        "LOCATION_CAPACITY_EXCEEDED" | "OCCUPIED_LOCATION_OR_CAPACITY" => {
                            "Sức chứa không đủ hoặc ô đang có hàng; dữ liệu chưa được thay đổi"
                        }
                        "OCCUPIED_LAYOUT_PARENT" => {
                            "Khu, dãy hoặc kệ còn hàng; không thể ngừng hoạt động"
                        }
                        "OCCUPIED_STORAGE_PROFILE" => {
                            "Không đổi đơn vị sức chứa hoặc điều kiện lưu trữ khi mã hàng còn tồn"
                        }
                        "STALE_STOCKTAKE" => {
                            "Tồn ở ô đã thay đổi từ lúc tạo kiểm kê; cần lập snapshot mới"
                        }
                        "STOCKTAKE_COUNT_REQUIRED" => "Cần ghi đủ số thực đếm trước khi gửi phê duyệt kiểm kê",
                        "IMMUTABLE_STOCKTAKE_SNAPSHOT" => "Snapshot kiểm kê được giữ nguyên từ lúc bắt đầu",
                        "IMMUTABLE_LOCATION_IDENTITY" | "IMMUTABLE_LAYOUT_IDENTITY" => "Mã định danh kho/vị trí được giữ nguyên khi đã có sơ đồ; có thể sửa tên hiển thị",
                        "INACTIVE_LOCATION" | "INACTIVE_LAYOUT_PARENT" => {
                            "Ô hoặc cấp chứa cha đã ngừng hoạt động"
                        }
                        "STORAGE_CONSTRAINT" => "Mã hàng không phù hợp điều kiện lưu trữ của ô",
                        "LOCATION_SETUP_REQUIRED" => "Kho chưa hoàn tất thiết lập vị trí",
                        "WAREHOUSE_LOCATION_RECONCILIATION" | "PHYSICAL_LEDGER_RECONCILIATION" => {
                            "Đối soát vị trí chưa khớp; toàn bộ thao tác đã được rollback"
                        }
                        "INSUFFICIENT_STOCK" => "Không đủ tồn kho",
                        "INACTIVE_PRODUCT" => "Sản phẩm ngừng hoạt động",
                        "INACTIVE_WAREHOUSE" => "Kho ngừng hoạt động",
                        "INACTIVE_SUPPLIER" => "Nhà cung cấp ngừng hoạt động",
                        _ => "Trạng thái giao dịch không cho phép thao tác này",
                    });
                }
                _ => {}
            }
        }
        tracing::error!(error_kind=?std::mem::discriminant(&err),"database operation failed");
        Self(
            StatusCode::SERVICE_UNAVAILABLE,
            "DATABASE_UNAVAILABLE",
            "Không thể xử lý dữ liệu; vui lòng thử lại".into(),
        )
    }
}
