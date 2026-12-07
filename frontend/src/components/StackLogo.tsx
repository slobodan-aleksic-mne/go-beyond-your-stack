import { Award } from "lucide-react";
import {
  siAndroid,
  siAngular,
  siClojure,
  siCplusplus,
  siCypress,
  siDart,
  siDjango,
  siDotnet,
  siElixir,
  siExpress,
  siFastapi,
  siFlask,
  siFlutter,
  siGin,
  siGo,
  siJavascript,
  siJest,
  siKotlin,
  siKtor,
  siLangchain,
  siLaravel,
  siNestjs,
  siNextdotjs,
  siNodedotjs,
  siNumpy,
  siOpenjdk,
  siPandas,
  siPhoenixframework,
  siPhp,
  siPython,
  siReact,
  siRuby,
  siRubyonrails,
  siRust,
  siScala,
  siSpringboot,
  siSwift,
  siTypescript,
  siVuedotjs,
  siWordpress,
  type SimpleIcon,
} from "simple-icons";

import { cn } from "@/lib/utils";

/** The logos the API may name, by simple-icons slug; imported one by one so the bundle keeps
 * only these. */
const ICONS: Record<string, SimpleIcon> = Object.fromEntries(
  [
    siAndroid,
    siAngular,
    siClojure,
    siCplusplus,
    siCypress,
    siDart,
    siDjango,
    siDotnet,
    siElixir,
    siExpress,
    siFastapi,
    siFlask,
    siFlutter,
    siGin,
    siGo,
    siJavascript,
    siJest,
    siKotlin,
    siKtor,
    siLangchain,
    siLaravel,
    siNestjs,
    siNextdotjs,
    siNodedotjs,
    siNumpy,
    siOpenjdk,
    siPandas,
    siPhoenixframework,
    siPhp,
    siPython,
    siReact,
    siRuby,
    siRubyonrails,
    siRust,
    siScala,
    siSpringboot,
    siSwift,
    siTypescript,
    siVuedotjs,
    siWordpress,
  ].map((i) => [i.slug, i]),
);

/** A stack's logo in its brand colour (a medal when the API names none). */
export function StackLogo({ slug, className }: { slug: string | null; className?: string }) {
  const icon = slug ? ICONS[slug] : undefined;
  if (!icon) return <Award aria-hidden className={cn("text-warning", className)} />;
  return (
    <svg aria-hidden viewBox="0 0 24 24" className={className} fill={`#${icon.hex}`}>
      <path d={icon.path} />
    </svg>
  );
}
