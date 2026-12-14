import { cn } from '../../lib/utils';

interface ProgressBarProps {
  percent: number;
  label?: string;
  tone?: 'accent' | 'success' | 'error';
}

const fillClasses: Record<NonNullable<ProgressBarProps['tone']>, string> = {
  accent: 'bg-accent',
  success: 'bg-emerald-500',
  error: 'bg-red-500',
};

export function ProgressBar({ percent, label, tone = 'accent' }: ProgressBarProps) {
  const clamped = Math.max(0, Math.min(100, percent));
  return (
    <div
      className="h-2 w-full overflow-hidden rounded-full bg-elevated"
      role="progressbar"
      aria-valuenow={clamped}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-label={label ?? 'Progress'}
    >
      <div
        className={cn('h-full transition-all duration-200', fillClasses[tone])}
        style={{ width: `${clamped}%` }}
      />
    </div>
  );
}
