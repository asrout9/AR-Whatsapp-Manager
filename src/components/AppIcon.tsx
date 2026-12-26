import React from 'react';

interface AppIconProps {
  size?: number;
  className?: string;
  style?: React.CSSProperties;
  grayscale?: boolean;
}

export function AppIcon({ size = 32, className, style, grayscale = false }: AppIconProps) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 512 512"
      className={className}
      style={{
        flexShrink: 0,
        filter: grayscale ? 'grayscale(100%)' : undefined,
        ...style,
      }}
    >
      <defs>
        <linearGradient id="arwm-bg-gradient" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#25D366" />
          <stop offset="1" stopColor="#128C7E" />
        </linearGradient>
      </defs>
      <rect width="512" height="512" rx="112" fill="url(#arwm-bg-gradient)" />
      {/* Speech bubble */}
      <path
        d="M256 112c-88 0-160 62-160 139 0 44 24 83 62 108l-16 57 66-36c15 4 31 6 48 6 88 0 160-62 160-139S344 112 256 112z"
        fill="#ffffff"
      />
      {/* Phone handset */}
      <path
        d="M205 190c-6 6-14 22-8 40 10 31 45 66 76 76 18 6 34-2 40-8 4-4 4-10 0-16l-18-18c-4-4-10-4-14 0l-8 8c-14-7-25-18-32-32l8-8c4-4 4-10 0-14l-18-18c-6-4-12-4-16 0z"
        fill="#25D366"
      />
    </svg>
  );
}
