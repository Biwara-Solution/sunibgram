import {
  Home,
  Compass,
  Users,
  Bell,
  Bookmark,
  User,
  Plus,
  MoreHorizontal,
  TrendingUp,
  Search,
  ArrowRight,
  MessageCircle,
  MessageSquare,
  Video,
  Hash,
  BarChart2,
  Heart,
  Repeat2,
  Calendar,
  Shield,
  Settings,
  Lock,
  KeyRound,
  UserCog,
  ChevronRight,
  Megaphone,
  Palette,
  Check,
  SquarePen,
  UserX,
  VolumeX,
  type AppIconType,
} from './icons';

const ICON_MAP: Record<string, AppIconType> = {
  home:         Home,
  explore:      Compass,
  users:        Users,
  bell:         Bell,
  bookmark:     Bookmark,
  user:         User,
  plus:         Plus,
  more:         MoreHorizontal,
  trending:     TrendingUp,
  search:       Search,
  arrowRight:   ArrowRight,
  reply:        MessageCircle,
  messages:     MessageSquare,
  video:        Video,
  hash:         Hash,
  poll:         BarChart2,
  heart:        Heart,
  repost:       Repeat2,
  calendar:     Calendar,
  shield:       Shield,
  settings:     Settings,
  lock:         Lock,
  key:          KeyRound,
  userCog:      UserCog,
  chevronRight: ChevronRight,
  feedback:     Megaphone,
  palette:      Palette,
  check:        Check,
  compose:      SquarePen,
  userX:        UserX,
  volumeX:      VolumeX,
};

interface IconProps {
  name: string;
  size?: number;
  color?: string;
  strokeWidth?: number;
  fill?: string;
}

export function Icon({ name, size = 18, color = 'currentColor', strokeWidth = 1.8, fill = 'none' }: IconProps) {
  const LucideIcon = ICON_MAP[name];
  if (!LucideIcon) return null;
  return <LucideIcon size={size} color={color} strokeWidth={strokeWidth} fill={fill} />;
}
