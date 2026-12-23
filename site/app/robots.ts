import type { MetadataRoute } from "next";
import { ADDRESS } from "../lib/address";

export default function robots(): MetadataRoute.Robots {
  return { rules: { userAgent: "*", allow: "/", disallow: "/download/" }, sitemap: `${ADDRESS}/sitemap.xml` };
}
