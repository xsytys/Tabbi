![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Tiếng Việt**

Tabbi là trình điều khiển bảng vẽ mã nguồn mở cho Windows. Bạn có thể dùng một vùng nhỏ khi chơi osu! và toàn bộ mặt bảng khi vẽ. Gán từng hồ sơ cho ứng dụng tương ứng để Tabbi tự chuyển khi bạn đổi ứng dụng.

**[Tải bộ cài · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Hướng dẫn (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [Ví dụ (EN)](../guide/HOWTO.md) · [Khắc phục sự cố (EN)](../guide/TROUBLESHOOTING.md)

## Chọn bản tải về

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · Cài cho tài khoản hiện tại, đã có sẵn .NET.
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · Giải nén toàn bộ tệp ZIP vào thư mục bạn có quyền ghi. Đã bao gồm .NET.
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · Bản nhỏ gọn hơn nếu máy đã có [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0).

Cửa sổ cài đặt cần [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Windows Ink yêu cầu Windows 10 phiên bản 1809 trở lên. Các tệp thực thi chưa có chữ ký Authenticode. Trước khi chạy, hãy đối chiếu mã SHA-256 của tệp đã tải với [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) của bản [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1).

## Lần đầu sử dụng

1. Thoát các chương trình khác đang điều khiển bảng vẽ từ khay hệ thống. Kết nối bảng vẽ rồi mở `Tabbi.exe`.
2. Trong trình thiết lập, chọn Desktop và một màn hình. Kiểm tra tên thiết bị và số liệu trong mục Bút và nút.
3. Ở mục Tổng quan, chọn “Bật nhập bằng bút” rồi nhấn “Áp dụng”. Thử đưa con trỏ đến cả bốn góc màn hình.
4. Ở mục Hồ sơ, nhấn “Nhân bản” và đặt tên cho bản sao. Sau khi đóng cửa sổ, bạn vẫn có thể tạm dừng nhập hoặc chọn “Thoát” từ biểu tượng cạnh đồng hồ.

![Trang tổng quan khi chưa kết nối bảng vẽ](../images/home-en.png)

*Trong ảnh minh họa bằng tiếng Anh, trình điều khiển đang chạy. Xem phần đầu cửa sổ để biết Tabbi đã nhận bảng vẽ chưa.*

## Điều chỉnh theo nhu cầu

**osu!** Hồ sơ chơi game mặc định dùng tọa độ tuyệt đối và tắt các bộ lọc. Khi giảm chiều rộng từ 100 xuống 70 mm, bạn chỉ cần di tay một đoạn ngắn hơn để đi hết màn hình. Nếu thường xuyên đi quá đích, hãy tăng chiều rộng. Competitive Mode giảm tần suất cập nhật hình xem trước và giữ nguyên các bộ lọc đã chọn.

**Vẽ.** Chọn Draw rồi bật Windows Ink trong phần mềm vẽ. Nếu nét quá đậm dù chỉ nhấn nhẹ, hãy hạ điểm điều chỉnh đầu tiên trên đường cong lực nhấn.

**Hai màn hình.** Trong Vùng làm việc, chọn màn hình chứa bản vẽ hoặc dùng cả hai cho màn hình nền. Hãy vẽ một hình tròn để kiểm tra tỷ lệ. Ở chế độ Tương đối, bạn có thể nhấc bút rồi đặt lại như khi dùng chuột. Mục Cài đặt có mười ngôn ngữ để chọn.

Trình điều khiển viết bằng Rust đọc dữ liệu bút và tính tọa độ. Trong Chẩn đoán, so sánh đường đi của bút khi bật và tắt bộ lọc làm mượt. Tần suất nhận dữ liệu và thời gian xử lý mỗi gói không cho biết mức sử dụng CPU hay thời gian chờ đến khi nét vẽ hiện lên.

[Bộ lọc](../guide/FILTERS.md) · [Kết quả đo](../PERFORMANCE.md) · [CLI](../CLI.md)

## Chuyển từ OpenTabletDriver

Sao lưu cài đặt của cả hai chương trình. Trong Hồ sơ, nhập bản sao `settings.json` của OTD và xem trước thay đổi. Khi xác nhận, Tabbi thay thế các hồ sơ và tạm dừng nhập. Cài riêng các DLL gốc trong Bộ lọc → OTD · .NET 10 → Tiện ích mở rộng.

> [!WARNING]
> DLL có cùng quyền với tài khoản của bạn. Chỉ cho phép mã mà bạn tin tưởng. Việc có tên trong danh mục không có nghĩa là osu! đã chấp thuận tiện ích đó.

Tabbi hoạt động độc lập với nhóm OTD và dùng dữ liệu thiết bị của dự án này. Cơ sở dữ liệu có 361 cấu hình. Với beta.2, nhóm phát triển đã đối chiếu 682 trường hợp đọc dữ liệu với OTD 0.6.8.1. Trong 62 phiên bản tiện ích tải được, 45 phiên bản đã được thử một số chức năng. Vẫn cần kiểm tra trên bảng vẽ thật và Windows 11.

[Danh sách bảng vẽ](../../COMPATIBILITY.md) · [Cài DLL](../guide/PLUGINS.md) · [Kết quả thử tiện ích](../../PLUGIN_COMPATIBILITY.md) · [Giới hạn](../../FEATURE_PARITY.md)

## Câu hỏi thường gặp

**Con trỏ đứng yên?** Kiểm tra xem đã bật nhập bằng bút và chọn đúng màn hình chưa. Nếu số liệu bút cũng không đổi, hãy thử cổng USB khác.

**Kênh Stable báo lỗi 404?** Hiện chỉ có bản Beta. Vào Cài đặt → Cập nhật, chọn Beta rồi nhấn “Áp dụng” và “Kiểm tra”. Bản [beta.2](../../CHANGELOG.md) chưa phát hành.

**Cài đặt nằm ở đâu?** Bản cài đặt dùng `%LOCALAPPDATA%\Tabbi`, bản Portable dùng thư mục `data`. Hãy thoát Tabbi trước khi sao chép. Bạn có thể khôi phục cài đặt cũ từ lịch sử hồ sơ.

**Gỡ Tabbi thế nào?** Tắt tùy chọn khởi động cùng Windows nếu đang dùng rồi thoát Tabbi. Gỡ bản cài đặt trong phần cài đặt của Windows. Với bản Portable, hãy sao lưu dữ liệu sang nơi khác trước khi xóa thư mục đã giải nén.

Khi báo lỗi, hãy ghi rõ mẫu bảng vẽ, phiên bản và các bước để tái hiện lỗi. Kiểm tra nội dung tệp trước khi chia sẻ.

[Báo lỗi](https://github.com/xsytys/Tabbi/issues) · [Quyền riêng tư](../../PRIVACY.md) · [Biên dịch](../../CONTRIBUTING.md) · [Kiến trúc](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [Ghi công](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
