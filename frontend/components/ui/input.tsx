'use client';

import * as React from 'react';
import { cn } from '@/lib/utils';

export const Input = React.forwardRef<HTMLInputElement, React.InputHTMLAttributes<HTMLInputElement>>(
  ({ className, style, ...props }, ref) => (
    <input
      ref={ref}
      className={cn(
        'flex h-11 w-full rounded-xl border bg-transparent px-3 py-2 text-sm outline-none transition-colors',
        'placeholder:text-[color:var(--ter)] focus-visible:ring-2 focus-visible:ring-[color:var(--link)]',
        className
      )}
      style={{
        borderColor: 'var(--line)',
        color: 'var(--text)',
        background: 'var(--raise)',
        ...style,
      }}
      {...props}
    />
  )
);

Input.displayName = 'Input';
