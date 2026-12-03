import {
  ArrowDown,
  ArrowUp,
  Battery,
  Bell,
  Bluetooth,
  Check,
  ChevronDown,
  ChevronLeft,
  CircleQuestionMark,
  Clock,
  Cpu,
  Flame,
  Footprints,
  HeartPulse,
  Lock,
  Moon,
  Paintbrush,
  Pencil,
  Plus,
  RefreshCw,
  Target,
  Trash2,
  Watch,
  Wind,
  Zap,
  type LucideIcon,
} from "lucide-react";

// os nomes dizem para que o ícone serve no app; trocar o desenho não mexe em quem usa
export const ICONS = {
  air: Wind,
  alarm: Bell,
  arrowDown: ArrowDown,
  arrowUp: ArrowUp,
  back: ChevronLeft,
  battery: Battery,
  bluetooth: Bluetooth,
  brush: Paintbrush,
  check: Check,
  chevron: ChevronDown,
  chip: Cpu,
  clock: Clock,
  edit: Pencil,
  flame: Flame,
  heart: HeartPulse,
  help: CircleQuestionMark,
  lock: Lock,
  moon: Moon,
  plus: Plus,
  steps: Footprints,
  sync: RefreshCw,
  target: Target,
  trash: Trash2,
  watch: Watch,
  zap: Zap,
} satisfies Record<string, LucideIcon>;

export type IconName = keyof typeof ICONS;

export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
  const Drawing = ICONS[name];
  return <Drawing size={size} strokeWidth={1.7} />;
}
