#include <windows.h>
#include <thumbcache.h>
#include <shobjidl.h>
#include <wrl.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.Data.Pdf.h>
#include <winrt/Windows.Graphics.Imaging.h>
#include <winrt/Windows.Storage.Streams.h>
#include <algorithm>
#include <cmath>
#include <cstring>
#include <thread>
#include <vector>

using namespace Microsoft::WRL;
using namespace winrt::Windows::Data::Pdf;
using namespace winrt::Windows::Graphics::Imaging;
using namespace winrt::Windows::Storage::Streams;

constexpr GUID provider_id{0xe395501a,0x68b4,0x4595,{0x8c,0x70,0x9c,0x7d,0xc3,0x49,0x2d,0x71}};
constexpr ULONG max_pdf = 32 * 1024 * 1024;
static LONG locks = 0;

static HRESULT render(const std::vector<uint8_t>& bytes, UINT edge, HBITMAP* bitmap) {
    InMemoryRandomAccessStream input;
    DataWriter writer(input);
    writer.WriteBytes(bytes);
    writer.StoreAsync().get();
    writer.DetachStream();
    input.Seek(0);
    auto doc = PdfDocument::LoadFromStreamAsync(input).get();
    if (!doc.PageCount()) return E_FAIL;
    auto page = doc.GetPage(0);
    const auto size = page.Size();
    const float longest = (std::max)(size.Width, size.Height);
    if (!std::isfinite(size.Width) || !std::isfinite(size.Height) || size.Width <= 0 || size.Height <= 0) return E_FAIL;
    const auto dimension = [edge, longest](float value) {
        return (std::max)(1u, static_cast<UINT>(std::round(value / longest * edge)));
    };
    PdfPageRenderOptions options;
    options.DestinationWidth(dimension(size.Width));
    options.DestinationHeight(dimension(size.Height));
    InMemoryRandomAccessStream output;
    page.RenderToStreamAsync(output, options).get();
    output.Seek(0);
    auto decoder = BitmapDecoder::CreateAsync(output).get();
    UINT width = decoder.PixelWidth(), height = decoder.PixelHeight();
    if (!width || !height || width > 1024 || height > 1024) return E_FAIL;
    auto pixels = decoder.GetPixelDataAsync(BitmapPixelFormat::Bgra8, BitmapAlphaMode::Ignore,
        BitmapTransform(), ExifOrientationMode::IgnoreExifOrientation,
        ColorManagementMode::DoNotColorManage).get().DetachPixelData();
    if (pixels.size() != width * height * 4) return E_FAIL;
    BITMAPINFO info{};
    info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth = static_cast<LONG>(width);
    info.bmiHeader.biHeight = -static_cast<LONG>(height);
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    void* bits{};
    auto image = CreateDIBSection(nullptr, &info, DIB_RGB_COLORS, &bits, nullptr, 0);
    if (!image) return E_OUTOFMEMORY;
    std::memcpy(bits, pixels.data(), pixels.size());
    *bitmap = image;
    return S_OK;
}

class Thumbnail final : public RuntimeClass<RuntimeClassFlags<ClassicCom>,
    IThumbnailProvider, IInitializeWithStream> {
    ComPtr<IStream> stream_;
public:
    HRESULT STDMETHODCALLTYPE Initialize(IStream* stream, DWORD) noexcept override {
        if (!stream) return E_POINTER;
        if (stream_) return HRESULT_FROM_WIN32(ERROR_ALREADY_INITIALIZED);
        stream_ = stream;
        return S_OK;
    }

    HRESULT STDMETHODCALLTYPE GetThumbnail(UINT edge, HBITMAP* bitmap, WTS_ALPHATYPE* alpha) noexcept override {
        if (!bitmap || !alpha) return E_POINTER;
        *bitmap = nullptr;
        *alpha = WTSAT_UNKNOWN;
        if (!stream_ || !edge) return E_INVALIDARG;
        try {
            STATSTG stat{};
            const auto hr = stream_->Stat(&stat, STATFLAG_NONAME);
            if (FAILED(hr)) return hr;
            if (!stat.cbSize.QuadPart || stat.cbSize.QuadPart > max_pdf)
                return HRESULT_FROM_WIN32(ERROR_FILE_TOO_LARGE);
            LARGE_INTEGER start{};
            winrt::check_hresult(stream_->Seek(start, STREAM_SEEK_SET, nullptr));
            std::vector<uint8_t> bytes(static_cast<size_t>(stat.cbSize.QuadPart));
            ULONG read{};
            winrt::check_hresult(stream_->Read(bytes.data(), static_cast<ULONG>(bytes.size()), &read));
            if (read != bytes.size()) return STG_E_READFAULT;
            HRESULT result = E_FAIL;
            // Windows Runtime async waits are performed in an MTA, even for an STA caller.
            std::thread worker([&] {
                try {
                    winrt::init_apartment();
                    try {
                        result = render(bytes, (std::min)(edge, 1024u), bitmap);
                    } catch (...) {
                        result = winrt::to_hresult();
                    }
                    winrt::uninit_apartment();
                } catch (...) {
                    result = winrt::to_hresult();
                }
            });
            worker.join();
            if (SUCCEEDED(result)) *alpha = WTSAT_RGB;
            return result;
        } catch (...) {
            return winrt::to_hresult();
        }
    }
};

class Factory final : public RuntimeClass<RuntimeClassFlags<ClassicCom>, IClassFactory> {
public:
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown* outer, REFIID iid, void** result) noexcept override {
        if (!result) return E_POINTER;
        *result = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        auto provider = Make<Thumbnail>();
        return provider ? provider.CopyTo(iid, result) : E_OUTOFMEMORY;
    }
    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) noexcept override {
        if (lock) InterlockedIncrement(&locks);
        else InterlockedDecrement(&locks);
        return S_OK;
    }
};

STDAPI DllGetClassObject(REFCLSID clsid, REFIID iid, void** result) {
    if (!result) return E_POINTER;
    *result = nullptr;
    if (clsid != provider_id) return CLASS_E_CLASSNOTAVAILABLE;
    Module<InProc>::GetModule();
    auto factory = Make<Factory>();
    return factory ? factory.CopyTo(iid, result) : E_OUTOFMEMORY;
}

STDAPI DllCanUnloadNow() {
    return InterlockedCompareExchange(&locks, 0, 0) == 0 &&
        Module<InProc>::GetModule().GetObjectCount() == 0 ? S_OK : S_FALSE;
}
