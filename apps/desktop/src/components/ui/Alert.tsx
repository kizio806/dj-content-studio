import { AlertTriangle, CheckCircle2, Info } from 'lucide-react';
import type { ReactNode } from 'react';
import { cn } from '../../lib/utils';

type Tone = 'error' | 'warning' | 'success' | 'info';

interface AlertProps {
  tone?: Tone;
  children: ReactNode;
  className?: string;
}

const toneClasses: Record<Tone, string> = {
  error: 'border-red-800/80 bg-red-950/60 text-red-200',
  warning: 'border-amber-700/80 bg-amber-950/50 text-amber-200',
  success: 'border-emerald-800/80 bg-emerald-950/50 text-emerald-200',
  info: 'border-sky-800/80 bg-sky-950/45 text-sky-200',
};

export function Alert({ tone = 'error', children, className }: AlertProps) {
  const Icon = tone === 'success' ? CheckCircle2 : tone === 'info' ? Info : AlertTriangle;

  return (
    <div
      role={tone === 'error' ? 'alert' : 'status'}
      className={cn(
        'flex items-start gap-2.5 rounded-md border px-3.5 py-2.5 text-sm',
        toneClasses[tone],
        className,
      )}
    >
      <Icon className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
      <div className="min-w-0 flex-1">{children}</div>
    </div>
  );
}
