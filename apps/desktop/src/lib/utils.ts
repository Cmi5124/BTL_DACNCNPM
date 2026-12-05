import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';
export function cn(...inputs: ClassValue[]) { return twMerge(clsx(inputs)); }
export function vnd(value: unknown) { const match = /^(-?)(\d+)(?:\.(\d+))?$/.exec(String(value)); if (!match) return '—'; const whole = BigInt(match[2]) + ((match[3]?.[0] || '0') >= '5' ? 1n : 0n); return new Intl.NumberFormat('vi-VN', { style: 'currency', currency: 'VND', maximumFractionDigits: 0 }).format(match[1] ? -whole : whole); }
export function qty(value: unknown) { const n = Number(value); return Number.isFinite(n) ? new Intl.NumberFormat('vi-VN').format(n) : '—'; }
export function display(value: unknown): string { if (value === null || value === undefined) return '—'; if (typeof value === 'boolean') return value ? 'Hoạt động' : 'Ngừng hoạt động'; if (Array.isArray(value)) return value.map(display).join(', '); return String(value); }
