//! What the assistant installs. Versions are fixed: these are the ones the
//! application was checked against, and the checksums make any other file fail.
//! Docker, Ollama and WSL update themselves afterwards.

pub struct Component {
    pub url: &'static str,
    pub file: &'static str,
    pub bytes: u64,
    /// Published by each maker (GitHub release or `checksums.txt`).
    pub sha256: &'static str,
}

pub const WSL: Component = Component {
    url: "https://github.com/microsoft/WSL/releases/download/3.0.5/wsl.3.0.5.0.x64.msi",
    file: "wsl.3.0.5.0.x64.msi",
    bytes: 367_788_032,
    sha256: "2313efc5873e3f8552f42e77f950fabd913c0289078fa89d2100f3421a525eaa",
};

pub const DOCKER: Component = Component {
    url: "https://desktop.docker.com/win/main/amd64/245822/Docker%20Desktop%20Installer.exe",
    file: "Docker Desktop Installer.exe",
    bytes: 623_969_712,
    sha256: "a5e299131c9c53d60f3f752b162078945eb5faf6eedcf0be20a214c6e6cea444",
};
pub const DOCKER_SIGNER: &str = "Docker Inc";
pub const DOCKER_LICENSE: &str =
    "https://www.docker.com/legal/docker-subscription-service-agreement/";

pub const OLLAMA: Component = Component {
    url: "https://github.com/ollama/ollama/releases/download/v0.40.26/OllamaSetup.exe",
    file: "OllamaSetup.exe",
    bytes: 2_109_369_192,
    sha256: "c9863bd8abebee1edc956b10513ee80e553e8a9e23c23b3b2ba342e9d4ffcd66",
};
pub const OLLAMA_SIGNER: &str = "Ollama Inc.";

pub const STRIX: Component = Component {
    url: "https://github.com/usestrix/strix/releases/download/v1.8.1/strix-1.8.1-linux-x86_64.tar.gz",
    file: "strix-1.8.1-linux-x86_64.tar.gz",
    bytes: 160_001_815,
    sha256: "22ba281c08ed12191555896fdaa83477b6530623039b3cbbc8f8e954b7c6b2bc",
};
/// The program inside the archive.
pub const STRIX_MEMBER: &str = "strix-1.8.1-linux-x86_64";

/// The image Strix 1.8.1 runs its tools in (`strix/config/settings.py`).
pub const SANDBOX_REPOSITORY: &str = "ghcr.io/usestrix/strix-sandbox";
pub const SANDBOX_TAG: &str = "1.4.2";

/// Microsoft's own list, the one `wsl --install` reads. Ubuntu moves old
/// releases away, so its address and checksum cannot be fixed here.
pub const DISTRIBUTIONS: &str =
    "https://raw.githubusercontent.com/microsoft/WSL/master/distributions/DistributionInfo.json";
pub const UBUNTU: &str = "Ubuntu-24.04";
