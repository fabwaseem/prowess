import type { NextConfig } from "next";

const config: NextConfig = {
  poweredByHeader: false,
  // The repository has other lockfiles; this app is only what is in here.
  turbopack: { root: import.meta.dirname },
  images: { qualities: [90] },
  async headers() {
    return [
      {
        source: "/:path*",
        headers: [
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "X-Frame-Options", value: "DENY" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
        ],
      },
    ];
  },
};

export default config;
