/**
 * Honest empty state: says what is missing and when it will exist.
 * Never renders sample content.
 */

import './EmptyState.css';

export interface EmptyStateProps {
  readonly title: string;
  readonly description: string;
  /** Milestone reference, shown as a quiet label under the description. */
  readonly note?: string;
}

export function EmptyState({ title, description, note }: EmptyStateProps) {
  return (
    <section className="sono-empty">
      <h2 className="sono-empty__title">{title}</h2>
      <p className="sono-empty__description">{description}</p>
      {note ? <p className="sono-empty__note">{note}</p> : null}
    </section>
  );
}
