import type { Metadata } from "next";
import { headers } from "next/headers";
import "./globals.css";

export async function generateMetadata(): Promise<Metadata> {
  const requestHeaders = await headers();
  const host = requestHeaders.get("x-forwarded-host") ?? requestHeaders.get("host") ?? "localhost:3001";
  const protocol = requestHeaders.get("x-forwarded-proto") ?? (host.startsWith("localhost") ? "http" : "https");

  return {
    metadataBase: new URL(`${protocol}://${host}`),
    title: "Mirox — A small kernel with big opinions",
    description: "A from-scratch x86-64 operating system kernel written in Rust. UEFI boot, owned protocols, deliberate architecture.",
    openGraph: {
      title: "Mirox — A small kernel with big opinions",
      description: "A from-scratch x86-64 operating system kernel written in Rust.",
      type: "website",
      images: [{ url: "/og.png", width: 1733, height: 909, alt: "Mirox — A small kernel with big opinions." }],
    },
    twitter: {
      card: "summary_large_image",
      title: "Mirox — A small kernel with big opinions",
      description: "A from-scratch x86-64 operating system kernel written in Rust.",
      images: ["/og.png"],
    },
  };
}

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return <html lang="en"><body>{children}</body></html>;
}
