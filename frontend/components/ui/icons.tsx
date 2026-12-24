import type { SVGProps } from 'react';

// The app's own icons, drawn on a 24 px grid with square corners. Every screen uses these,
// so an icon looks the same everywhere. `fill="currentColor"` gives the pressed version.
export type IconProps = SVGProps<SVGSVGElement> & { size?: number | string };
export type AppIconType = React.ComponentType<IconProps>;

function draw(shape: React.ReactNode): AppIconType {
  return function AppIcon({ size = 20, style, ...rest }: IconProps) {
    return (
      <svg
        aria-hidden={rest['aria-label'] ? undefined : true}
        role={rest['aria-label'] ? 'img' : undefined}
        width={size}
        height={size}
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.9}
        {...rest}
        style={{ flex: 'none', ...style }}
      >
        {shape}
      </svg>
    );
  };
}

export const X = draw(<path d="m6 6 12 12M18 6 6 18"/>);
export const ArrowLeft = draw(<path d="M20 12H5M11 5.5 4.5 12l6.5 6.5"/>);
export const CalendarDays = draw(<path d="M4 6h16v14H4ZM4 10.5h16M8.5 3.5V8M15.5 3.5V8"/>);
export const Calendar = CalendarDays;
export const CalendarClock = CalendarDays;
export const CalendarPlus = CalendarDays;
export const MapPin = draw(<><path d="M12 21c-4.3-4.6-6.5-8-6.5-10.8a6.5 6.5 0 0 1 13 0C18.5 13 16.3 16.4 12 21Z"/><circle cx="12" cy="10" r="2.3"/></>);
export const Search = draw(<><circle cx="10.5" cy="10.5" r="6.3"/><path d="m15.3 15.3 5.2 5.2"/></>);
export const Compass = Search;
export const Check = draw(<path d="m5 12.5 4.6 4.6L19 7.5"/>);
export const MoreHorizontal = draw(<g fill="currentColor" stroke="none"><circle cx="5.5" cy="12" r="1.7"/><circle cx="12" cy="12" r="1.7"/><circle cx="18.5" cy="12" r="1.7"/></g>);
export const Users = draw(<><circle cx="9" cy="8.5" r="3.4"/><path d="M2.8 19.5c.5-3.6 2.9-5.4 6.2-5.4s5.7 1.8 6.2 5.4"/><path d="M15.5 5.4a3.4 3.4 0 0 1 0 6.2M17.5 14.5c2.1.7 3.4 2.3 3.7 5"/></>);
export const Bookmark = draw(<path d="M6 4h12v16.5l-6-4.6-6 4.6Z"/>);
export const MessageCircle = draw(<path d="M20.2 11.7a7.9 7.7 0 0 1-11.6 6.8L4.3 19.7l1.1-4.2a7.7 7.7 0 1 1 14.8-3.8Z"/>);
export const Reply = MessageCircle;
export const Repeat2 = draw(<path d="M4 11V7h13M13.8 3.8 17 7l-3.2 3.2M20 13v4H7M10.2 20.2 7 17l3.2-3.2"/>);
export const Heart = draw(<path d="M12 20.2 4.2 12.5a4.8 4.8 0 0 1 6.8-6.8l1 1 1-1a4.8 4.8 0 0 1 6.8 6.8Z"/>);
export const Plus = draw(<path d="M12 5v14M5 12h14"/>);
export const Trash2 = draw(<path d="M4.5 7h15M9 7V4h6v3M6.5 7l.8 13h9.4l.8-13"/>);
export const ChevronRight = draw(<path d="m9.5 6 6 6-6 6"/>);
export const ChevronDown = draw(<path d="m6 9.5 6 6 6-6"/>);
export const ChevronLeft = draw(<path d="m14.5 6-6 6 6 6"/>);
export const LoaderCircle = draw(<path d="M12 3.8A8.2 8.2 0 1 1 3.8 12"/>);
export const Loader2 = LoaderCircle;
export const Pencil = draw(<path d="M4.5 19.5v-4L15.5 4.5l4 4-11 11Z"/>);
export const SquarePen = Pencil;
export const Send = draw(<path d="M4 12 20 4.5 15.5 20l-3.7-6.3Z"/>);
export const Globe = draw(<><circle cx="12" cy="12" r="8.2"/><path d="M3.8 12h16.4M12 3.8c2.5 2.5 3.5 5.3 3.5 8.2s-1 5.7-3.5 8.2c-2.5-2.5-3.5-5.3-3.5-8.2s1-5.7 3.5-8.2Z"/></>);
export const GraduationCap = draw(<path d="M2.5 9 12 4.5 21.5 9 12 13.5ZM6.5 11v5c3.3 2.4 7.7 2.4 11 0v-5M21.5 9v5.5"/>);
export const Download = draw(<path d="M12 4v11.5m-4.8-4.7 4.8 4.8 4.8-4.8M5 20h14"/>);
export const Clock = draw(<><circle cx="12" cy="12" r="8.2"/><path d="M12 7.5V12l3 2"/></>);
export const ShieldCheck = draw(<path d="M12 3.5 5 6v6c0 4 2.7 6.8 7 8.7 4.3-1.9 7-4.7 7-8.7V6ZM8.8 12l2.4 2.4 4.2-4.6"/>);
export const ArrowRight = draw(<path d="M4 12h15M13 5.5 19.5 12 13 18.5"/>);
export const ArrowUp = draw(<path d="M12 20V5M5.5 11 12 4.5 18.5 11"/>);
export const ArrowDown = draw(<path d="M12 4v15M5.5 13 12 19.5 18.5 13"/>);
export const ArrowUpRight = draw(<path d="M6 18 18 6M8.5 6H18v9.5"/>);
export const MessageSquare = draw(<path d="M4 5h16v11.5h-8.6L6.8 20v-3.5H4Z"/>);
export const MessageSquareText = MessageSquare;
export const AtSign = draw(<><circle cx="12" cy="12" r="3.6"/><path d="M15.6 8.5V13a2.3 2.3 0 0 0 4.6 0v-1a8.2 8.2 0 1 0-3.3 6.6"/></>);
export const Flag = draw(<path d="M6 21V4h12l-2.5 4L18 12H6"/>);
export const TrendingUp = draw(<path d="M4 20h16M6.5 16.5v-5M12 16.5V5M17.5 16.5V9"/>);
export const BarChart3 = TrendingUp;
export const BarChart2 = draw(<path d="M4 6h12M4 12h16M4 18h8"/>);
export const Lock = draw(<path d="M5.5 11h13v9h-13ZM8.5 11V8a3.5 3.5 0 0 1 7 0v3"/>);
export const PollBars = draw(<path d="M4 6h12M4 12h16M4 18h8"/>);
export const Smile = draw(<><circle cx="12" cy="12" r="8.2"/><path d="M8.5 14c.8 1.4 2 2.1 3.5 2.1s2.7-.7 3.5-2.1M9 9.5v.6M15 9.5v.6"/></>);
export const Shield = draw(<path d="M12 3.5 5 6v6c0 4 2.7 6.8 7 8.7 4.3-1.9 7-4.7 7-8.7V6Z"/>);
export const ShieldAlert = draw(<path d="M12 3.5 5 6v6c0 4 2.7 6.8 7 8.7 4.3-1.9 7-4.7 7-8.7V6ZM12 8v5M12 15.5v.6"/>);
export const UserCheck = draw(<><circle cx="9.5" cy="8" r="3.7"/><path d="M2.8 20c.6-4 3.3-5.8 6.7-5.8 2 0 3.7.6 4.9 1.9M15.5 18l2.2 2.2 4-4.4"/></>);
export const UserPlus = draw(<><circle cx="9.5" cy="8" r="3.7"/><path d="M2.8 20c.6-4 3.3-5.8 6.7-5.8 2 0 3.7.6 4.9 1.9M18.5 14.5v6.5M15.2 17.7h6.5"/></>);
export const UserX = draw(<><circle cx="9.5" cy="8" r="3.7"/><path d="M2.8 20c.6-4 3.3-5.8 6.7-5.8 2 0 3.7.6 4.9 1.9M16 15.5l5 5M21 15.5l-5 5"/></>);
export const UserCog = draw(<><circle cx="9.5" cy="8" r="3.7"/><path d="M2.8 20c.6-4 3.3-5.8 6.7-5.8M13.5 15.5h8M13.5 19.5h8"/><circle cx="16" cy="15.5" r="1.3"/><circle cx="19" cy="19.5" r="1.3"/></>);
export const Bell = draw(<><path d="M6 16.5v-6a6 6 0 0 1 12 0v6l1.6 1.8H4.4Z"/><path d="M10 21h4"/></>);
export const BellOff = draw(<path d="M6 16.5v-6a6 6 0 0 1 12 0v6l1.6 1.8H4.4ZM10 21h4M4 4l16 16"/>);
export const EyeOff = draw(<path d="M2.8 12C5 8 8.2 6 12 6s7 2 9.2 6c-2.2 4-5.4 6-9.2 6s-7-2-9.2-6ZM4 20 20 4"/>);
export const Eye = draw(<><path d="M2.8 12C5 8 8.2 6 12 6s7 2 9.2 6c-2.2 4-5.4 6-9.2 6s-7-2-9.2-6Z"/><circle cx="12" cy="12" r="2.6"/></>);
export const ImagePlus = draw(<><path d="M4 5h16v14H4Z"/><path d="m4 16 4.8-4.8 4 4 2.7-2.7L20 17"/><circle cx="15.5" cy="8.8" r="1.2"/></>);
export const ImageIcon = ImagePlus;
export const Images = ImagePlus;
export const Tags = draw(<><path d="M4 4h8l8 8-8 8-8-8Z"/><circle cx="8.3" cy="8.3" r="1.2"/></>);
export const AlertTriangle = draw(<path d="M12 4 3 20h18ZM12 10v4.5M12 17v.5"/>);
export const BookOpen = draw(<path d="M6 3.5h8l4 4V20.5H6ZM14 3.5v4h4"/>);
export const FileText = BookOpen;
export const User = draw(<><circle cx="12" cy="8" r="3.9"/><path d="M4.5 20.5c.7-4.2 3.6-6.2 7.5-6.2s6.8 2 7.5 6.2"/></>);
export const Film = draw(<path d="M3.5 6.5h11.5v11H3.5ZM15 11l5.5-3.5v9L15 13"/>);
export const Video = Film;
export const Bug = draw(<path d="M8 9.5h8V15a4 4 0 0 1-8 0ZM9.5 9.5V8a2.5 2.5 0 0 1 5 0v1.5M3.8 12.5H8M16 12.5h4.2M4.8 19 8.3 16.5M15.7 16.5 19.2 19M5 7l3 2.5M19 7l-3 2.5"/>);
export const Hammer = draw(<path d="M5 4h9l3.5 3.5-3 3L12 8H5ZM10 10.5 4.5 20"/>);
export const Link2 = draw(<path d="M10 14 14 10M8.5 11 5.8 13.7a3.2 3.2 0 0 0 4.5 4.5L13 15.5M11 8.5l2.7-2.7a3.2 3.2 0 0 1 4.5 4.5L15.5 13"/>);
export const Camera = draw(<><path d="M4 7.5h3.5L9 5h6l1.5 2.5H20V19H4Z"/><circle cx="12" cy="13" r="3.2"/></>);
export const LogOut = draw(<path d="M13 4H5v16h8M10 12h10.5M17 8.5l3.5 3.5-3.5 3.5"/>);
export const Pin = draw(<path d="M9 4h6l-.8 6 3.3 3.5H6.5L9.8 10ZM12 13.5V20.5"/>);
export const PinOff = draw(<path d="M9 4h6l-.8 6 3.3 3.5H6.5L9.8 10ZM12 13.5V20.5M4 4l16 16"/>);
export const LayoutDashboard = draw(<path d="M4 4h7v9H4ZM14.5 4H20v5h-5.5ZM14.5 12.5H20V20h-5.5ZM4 16.5h7V20H4Z"/>);
export const LayoutGrid = LayoutDashboard;
export const Database = draw(<path d="M4.5 6.5c0-1.7 3.4-3 7.5-3s7.5 1.3 7.5 3-3.4 3-7.5 3-7.5-1.3-7.5-3ZM4.5 6.5v11c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3v-11M4.5 12c0 1.7 3.4 3 7.5 3s7.5-1.3 7.5-3"/>);
export const Folder = draw(<path d="M3.5 6h6l2 2.5h9V19h-17Z"/>);
export const List = draw(<path d="M8.5 7H20M8.5 12H20M8.5 17H20M4 7h1.5M4 12h1.5M4 17h1.5"/>);
export const Minus = draw(<path d="M5 12h14"/>);
export const Paperclip = draw(<path d="m19.5 11.5-7.7 7.7a4.6 4.6 0 0 1-6.5-6.5l8-8a3 3 0 0 1 4.3 4.3l-7.9 7.9a1.5 1.5 0 0 1-2.1-2.1l7-7"/>);
export const Share2 = draw(<path d="M12 15V4M7.8 8.2 12 4l4.2 4.2M5 13v7h14v-7"/>);
export const Palette = draw(<><circle cx="12" cy="12" r="4"/><path d="M12 3v2.5M12 18.5V21M3 12h2.5M18.5 12H21M5.6 5.6l1.8 1.8M16.6 16.6l1.8 1.8M5.6 18.4l1.8-1.8M16.6 7.4l1.8-1.8"/></>);
export const Sun = Palette;
export const CheckCheck = draw(<path d="m2.5 12.5 4.3 4.3L15 8M11.5 16.2l.8.6L21 8"/>);
export const ThumbsUp = draw(<path d="M4 10.5h3.5V20H4ZM7.5 10.5 11.5 4c1.7 0 2.5 1.2 2.2 2.8L13 10h6.5l-1.7 10H7.5"/>);
export const ThumbsDown = draw(<path d="M4 13.5h3.5V4H4ZM7.5 13.5l4 6.5c1.7 0 2.5-1.2 2.2-2.8L13 14h6.5L17.8 4H7.5"/>);
export const KeyRound = draw(<><circle cx="8" cy="15.5" r="4"/><path d="M11 12.5 19.5 4M15.5 8l3.5 3.5"/></>);
export const Hash = draw(<path d="M9.5 4 7.5 20M16.5 4l-2 16M4.5 9h16M3.5 15h16"/>);
export const VolumeX = draw(<path d="M4 9.5v5h3.5L12 18.5v-13L7.5 9.5ZM16 9.5l4.5 5M20.5 9.5l-4.5 5"/>);
export const Settings = draw(<><path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/></>);
export const Sticker = draw(<path d="M4 4h16v10l-6 6H4ZM20 14h-6v6"/>);
export const Mic = draw(<path d="M9 4.5h6V12a3 3 0 0 1-6 0ZM5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3"/>);
export const Square = draw(<path d="M6 6h12v12H6Z"/>);
export const Play = draw(<path d="M7 4.5 19.5 12 7 19.5Z"/>);
export const Pause = draw(<path d="M8 5v14M16 5v14"/>);
export const Info = draw(<><circle cx="12" cy="12" r="8.2"/><path d="M12 11v5.5M12 7.5v.6"/></>);
export const Ban = draw(<><circle cx="12" cy="12" r="8.2"/><path d="m6.3 6.3 11.4 11.4"/></>);
export const Megaphone = draw(<path d="M4 10v4h3.5L18.5 19V5L7.5 10ZM8 14l1.5 6h2.5l-1-5"/>);
export const Copy = draw(<path d="M8.5 8.5H20V20H8.5ZM15.5 8.5V4H4v11.5h4.5"/>);
export const Mail = draw(<path d="M3.5 5.5h17v13h-17ZM3.5 6.5l8.5 6.5 8.5-6.5"/>);
export const RefreshCw = draw(<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3L19.5 9M19.5 4v5h-5"/>);
export const Filter = draw(<path d="M4 7h16M7 12h10M10 17h4"/>);
export const Table2 = draw(<path d="M4 4.5h16v15H4ZM4 9.5h16M4 14.5h16M10 9.5v10"/>);
export const ChevronsUpDown = draw(<path d="m8 9.5 4-4 4 4M8 14.5l4 4 4-4"/>);
export const Maximize2 = draw(<path d="M14 4h6v6M10 20H4v-6M20 4l-7 7M4 20l7-7"/>);
export const CheckCircle2 = draw(<><circle cx="12" cy="12" r="8.2"/><path d="m8.3 12.2 2.6 2.6 4.8-5.2"/></>);
export const Home = draw(<path d="M4 10.8 12 4l8 6.8V20h-5.4v-5.6H9.4V20H4Z"/>);
export const Quote = draw(<path d="M4 5h16v14H4ZM8 10h8M8 14h5"/>);
export const Menu = draw(<path d="M4 7h16M4 12h16M4 17h16"/>);
export const Moon = draw(<path d="M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10Z"/>);
export const Columns = draw(<path d="M4 4.5h16v15H4ZM9.3 4.5v15M14.7 4.5v15"/>);
export const Archive = draw(<path d="M3.5 4.5h17v4h-17ZM5 8.5V20h14V8.5M9.5 12.5h5"/>);
export const PanelClose = draw(<path d="M4 4.5h16v15H4ZM9.5 4.5v15M16 9.5 13.5 12l2.5 2.5"/>);
export const PanelOpen = draw(<path d="M4 4.5h16v15H4ZM9.5 4.5v15M13.5 9.5 16 12l-2.5 2.5"/>);
