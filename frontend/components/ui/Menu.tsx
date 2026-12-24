'use client';

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type ButtonHTMLAttributes,
  type CSSProperties,
  type ReactNode,
} from 'react';

const CloseMenu = createContext<() => void>(() => {});

interface MenuProps {
  label: string;
  /** Gets the props of the button that opens the menu. */
  trigger: (props: ButtonHTMLAttributes<HTMLButtonElement>) => ReactNode;
  children: ReactNode;
  align?: 'start' | 'end';
  width?: number;
  className?: string;
  style?: CSSProperties;
  onClose?: () => void;
}

/** Opens on click or Enter, moves with the arrow keys, closes with Escape or a click outside. */
export function Menu({ label, trigger, children, align = 'end', width, className, style, onClose }: MenuProps) {
  const [open, setOpen] = useState(false);
  const buttonId = useId();
  const root = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLDivElement>(null);

  const close = useCallback(
    (backToButton = true) => {
      setOpen(false);
      onClose?.();
      if (backToButton) document.getElementById(buttonId)?.focus({ preventScroll: true });
    },
    [onClose, buttonId],
  );

  // The menu is a popover, so nothing around the button can cut it off.
  useLayoutEffect(() => {
    const menu = list.current;
    if (!open || !root.current || !menu) return;
    if (!menu.matches(':popover-open')) menu.showPopover();
    const button = root.current.getBoundingClientRect();
    const { offsetWidth: w, offsetHeight: h } = menu;
    const below = button.bottom + 4;
    const left = align === 'end' ? button.right - w : button.left;
    menu.style.left = `${Math.max(8, Math.min(left, window.innerWidth - w - 8))}px`;
    menu.style.top = `${Math.max(8, below + h + 8 > window.innerHeight ? button.top - h - 4 : below)}px`;
    menu.querySelector<HTMLElement>('[role^=menuitem]')?.focus({ preventScroll: true });
    // A new label means other items, such as a submenu, so the focus goes to the first one again.
  }, [open, align, label]);

  useEffect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      if (!root.current?.contains(e.target as Node)) close(false);
    };
    // Only a part of the page that has the button in it moves the menu away from it.
    const moved = (e: Event) => {
      if (e.type === 'resize' || (e.target as Node).contains(root.current)) {
        close(!!list.current?.contains(document.activeElement));
      }
    };
    document.addEventListener('pointerdown', outside);
    window.addEventListener('scroll', moved, true);
    window.addEventListener('resize', moved);
    return () => {
      document.removeEventListener('pointerdown', outside);
      window.removeEventListener('scroll', moved, true);
      window.removeEventListener('resize', moved);
    };
  }, [open, close]);

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (!open) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      close();
      return;
    }
    if (e.key === 'Tab') {
      close();
      return;
    }
    const items = [...(list.current?.querySelectorAll<HTMLElement>('[role^=menuitem]') ?? [])];
    const at = items.indexOf(document.activeElement as HTMLElement);
    const next = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[e.key];
    if (next === undefined) return;
    e.preventDefault();
    items.at(next % items.length)?.focus();
  };

  return (
    // A menu can sit inside a post that opens on click, so clicks in it stay here.
    <div
      ref={root}
      className={className}
      style={{ position: 'relative', ...style }}
      onKeyDown={onKeyDown}
      onClick={(e) => e.stopPropagation()}
    >
      {trigger({
        id: buttonId,
        type: 'button',
        'aria-haspopup': 'menu',
        'aria-expanded': open,
        onClick: () => (open ? close() : setOpen(true)),
      })}
      {open && (
        <div
          ref={list}
          popover="manual"
          role="menu"
          aria-label={label}
          className="menu"
          style={{ width }}
        >
          <CloseMenu.Provider value={close}>{children}</CloseMenu.Provider>
        </div>
      )}
    </div>
  );
}

interface MenuItemProps {
  children: ReactNode;
  icon?: ReactNode;
  danger?: boolean;
  /** For a choice out of a few, such as the theme. */
  checked?: boolean;
  /** A choice that is on or off by itself. */
  role?: 'menuitemcheckbox';
  keepOpen?: boolean;
  onSelect: () => void;
}

export function MenuItem({ children, icon, danger, checked, role, keepOpen, onSelect }: MenuItemProps) {
  const close = useContext(CloseMenu);
  return (
    <button
      type="button"
      role={role ?? (checked === undefined ? 'menuitem' : 'menuitemradio')}
      aria-checked={checked}
      className={`menu-item${danger ? ' is-danger' : ''}`}
      onClick={() => {
        if (!keepOpen) close();
        onSelect();
      }}
    >
      {children}
      {icon}
    </button>
  );
}
