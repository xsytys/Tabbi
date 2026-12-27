# Tabbi · Windows 10 và 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Tiếng Việt**

Tabbi là trình điều khiển bảng vẽ mã nguồn mở, được viết bằng Rust. Nếu bạn chỉ dùng một vùng nhỏ khi chơi osu! nhưng cần cả mặt bảng để vẽ, hãy lưu hai cấu hình riêng. Bạn có thể chuyển đổi ngay từ khay hệ thống Windows.

## Tải Tabbi · Windows x64 · Beta

**[Trình cài đặt đề xuất (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [Ghi chú phát hành](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[Các mẫu bảng vẽ](../../COMPATIBILITY.md) · [Kết quả thử tiện ích OTD](../../PLUGIN_COMPATIBILITY.md) · [Quyền riêng tư](../../PRIVACY.md)

## Điều chỉnh theo nhu cầu

- **Chơi osu!** Cấu hình Competitive ban đầu tắt mọi bộ lọc. Khi bật chế độ thi đấu trong cấu hình có sẵn, bạn vẫn giữ nguyên vùng hoạt động, nút bấm và bộ lọc. Khung xem trước cập nhật thưa hơn nhưng trình điều khiển vẫn xử lý từng gói dữ liệu từ bút.
- **Vẽ** Chọn Draw để dùng Windows Ink. Nếu chỉ chạm nhẹ mà nét đã quá đậm, hãy chỉnh đường cong lực nhấn. Ink cần Windows 10 phiên bản 1809 trở lên và ứng dụng tương thích.
- **Hai màn hình** Gán bút cho riêng màn hình dùng để vẽ. Giữ tỉ lệ vùng hoạt động giống tỉ lệ màn hình để hình tròn không bị kéo thành hình bầu dục.

## Cài đặt và sử dụng lần đầu

**Setup** cài Tabbi cho tài khoản hiện tại và tạo lối tắt. Với **Portable**, hãy giải nén toàn bộ ZIP vào thư mục có quyền ghi. **Portable Net10** nhẹ hơn nếu máy đã cài [.NET 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) cho toàn hệ thống. Hai bản còn lại có sẵn .NET. Giao diện cần [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Các tệp EXE chưa có chữ ký Authenticode. Hãy đối chiếu mã SHA-256 trước khi chạy.

1. Đóng các trình điều khiển khác đang dùng cùng bảng vẽ. Kết nối bảng và mở **Tabbi.exe** bằng quyền người dùng thông thường.
2. Chọn màn hình và cấu hình. Kiểm tra đầu bút và nút bấm. Bật đầu ra, áp dụng thay đổi rồi thử bốn góc vùng hoạt động.
3. Khi đóng cửa sổ, bạn vẫn có thể tạm dừng đầu ra hoặc đổi cấu hình từ khay hệ thống. Trong phần cài đặt, chọn kênh cập nhật Stable hoặc Beta.

## Chuyển từ OpenTabletDriver

Nhập một bản sao cấu hình và kiểm tra vùng ánh xạ. Bạn có thể tìm DLL gốc trong **Bộ lọc → OTD · .NET 10 → Tiện ích mở rộng**. Các tiện ích có cùng quyền Windows với bạn, vì vậy chỉ cho phép nguồn đáng tin cậy. Bộ lọc làm mượt có thể giảm rung và tăng độ trễ. Việc xuất hiện trong danh mục OTD không có nghĩa là osu! đã phê duyệt.

Cơ sở dữ liệu có 361 định nghĩa bảng vẽ. Chúng tôi đã tải thành công 62 phiên bản tiện ích cho OTD 0.6.8.1 và thử một số chức năng của 45 phiên bản trong bộ nhớ. Vẫn cần kiểm tra trên bảng vẽ thật và Windows 11.

Tabbi là dự án độc lập với nhóm OpenTabletDriver. [Giới hạn](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [Giấy phép bên thứ ba](../../THIRD_PARTY_NOTICES.md) · [Biên dịch](../../CONTRIBUTING.md) · [Báo lỗi](https://github.com/xsytys/Tabbi/issues)
