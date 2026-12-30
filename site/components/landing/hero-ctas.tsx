import * as React from "react";
import Image from "next/image";
import Link from "next/link";
import { Download } from "lucide-react";
import { GithubIcon } from "@/components/icons";
import { buttonVariants } from "@/components/ui/button";
import { cn } from "@/lib/utils";

export function GithubMark() {
  return <GithubIcon className="size-4" />;
}

const ICON = { size: 14, strokeWidth: 2, absoluteStrokeWidth: true } as const;

type CtaProps = {
  href: string;
  external?: boolean;
  icon?: React.ReactNode;
  children: React.ReactNode;
};

function CtaShell({
  href,
  external,
  className,
  children,
}: CtaProps & { className: string }) {
  if (external) {
    return (
      <a href={href} target="_blank" rel="noopener noreferrer" className={className}>
        {children}
      </a>
    );
  }
  return (
    <Link href={href} className={className}>
      {children}
    </Link>
  );
}

// Store logo from https://apps.microsoft.com/assets/icons/logo-64x64.png
export function MicrosoftStoreCta({ compact = false }: { compact?: boolean }) {
  return (
    <HeroGhostCta
      href="https://apps.microsoft.com/detail/9P1BKK9VJV78?hl=en-us&gl=IN&ocid=pdpshare"
      external
      size={compact ? "default" : "lg"}
      icon={<Image src="/microsoft-store.png" alt="" width={16} height={16} unoptimized />}
    >
      microsoft store
    </HeroGhostCta>
  );
}

export function HeroPrimaryCta({ href, external, children }: Omit<CtaProps, "icon">) {
  return (
    <CtaShell
      href={href}
      external={external}
      className={cn(buttonVariants({ variant: "default", size: "lg" }), "[&_svg]:size-3.5")}
    >
      <Download {...ICON} />
      {children}
    </CtaShell>
  );
}

export function HeroGhostCta({ href, external, icon, children, size = "lg" }: CtaProps & { size?: "default" | "lg" }) {
  return (
    <CtaShell
      href={href}
      external={external}
      className={cn(
        buttonVariants({ variant: "outline", size }),
        // Glassy on arrival AND hover: backdrop-blur stays put so only
        // the bg fill swaps (no blur toggle = no hover jank).
        "bg-white/80 backdrop-blur-xl hover:bg-white/50 [&_svg]:size-4"
      )}
    >
      {icon}
      {children}
    </CtaShell>
  );
}
