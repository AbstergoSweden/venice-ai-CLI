class Venice < Formula
  desc "Privacy-first Venice.ai CLI"
  homepage "https://github.com/AbstergoSweden/venice-ai-CLI"
  version "0.1.0"
  url "https://github.com/AbstergoSweden/venice-ai-CLI/releases/download/v0.1.0/venice-v0.1.0-aarch64-apple-darwin.tar.gz"
  sha256 "683ff1fc7f78d42ac9f2b32e33970d1f666d069e48209d9747fc8b117693f67d"
  license "MIT"

  depends_on arch: :arm64

  def install
    bin.install "venice"
  end

  test do
    system "#{bin}/venice", "--help"
  end
end
