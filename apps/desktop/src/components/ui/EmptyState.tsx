import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

interface EmptyStateProps {
  icon: LucideIcon;
  title: string;
  description: string;
  action?: ReactNode;
}

export function EmptyState({ icon: Icon, title, description, action }: EmptyStateProps) {
  return (
    <div className="flex flex-col items-center justify-center rounded-lg border border-dashed border-border-default bg-panel px-6 py-12 text-center">
      <div className="flex h-11 w-11 items-center justify-center rounded-lg border border-border-default bg-panel-alt text-secondary">
        <Icon className="h-5 w-5" aria-hidden="true" />
      </div>
      <h3 className="mt-4 text-sm font-semibold text-primary">{title}</h3>
      <p className="mt-1.5 max-w-md text-xs leading-relaxed text-secondary">{description}</p>
      {action && <div className="mt-5">{action}</div>}
    </div>
  );
}
