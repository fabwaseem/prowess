import type { MetadataRoute } from "next";
import { ADDRESS } from "../lib/address";

export default function sitemap(): MetadataRoute.Sitemap {
  return [{ url: ADDRESS, changeFrequency: "weekly" }];
}
