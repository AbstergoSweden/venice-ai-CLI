class Venice < Formula
  desc "Privacy-first Venice.ai CLI"
  homepage "https://github.com/AbstergoSweden/venice-ai-CLI"
  version "0.1.0"
  url "https://github.com/AbstergoSweden/venice-ai-CLI/releases/download/v0.1.0/venice-v0.1.0-aarch64-apple-darwin.tar.gz"
  sha256 "10f5b6a17ed2e7499a705c5cf5e1b60d92886897b08468827956cc790a22de26"
  license "MIT"

  depends_on arch: :arm64

  def install
    bin.install "venice"
  end

  test do
    system "#{bin}/venice", "--help"
  end
end
