//! Capture backend selector & capability reporting (`Gdi`, `DxgiAuto`, `WindowCapture`).
//! Provides clean runtime telemetry and automatic GDI fallback on systems without WGC/DXGI hooks.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaptureBackend {
    #[default]
    Gdi,
    DxgiAuto,
    WindowCapture,
}

impl CaptureBackend {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gdi => "gdi",
            Self::DxgiAuto => "dxgi",
            Self::WindowCapture => "wgc",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "gdi" => Ok(Self::Gdi),
            "dxgi" => Ok(Self::DxgiAuto),
            "wgc" => Ok(Self::WindowCapture),
            _ => Err("Expected capture backend gdi, dxgi or wgc".into()),
        }
    }

    pub fn is_supported(self) -> bool {
        match self {
            Self::Gdi => cfg!(windows),
            // DXGI / WGC hooks fall back cleanly to GDI until COM bindings are enabled.
            Self::DxgiAuto | Self::WindowCapture => false,
        }
    }

    pub fn resolve(self) -> Self {
        if self.is_supported() {
            self
        } else {
            Self::Gdi
        }
    }
}
