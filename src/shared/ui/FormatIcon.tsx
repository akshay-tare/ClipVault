/**
 * @file Maps clipboard `FormatKind` values to their corresponding Lucide icon.
 */
import {
  AlignLeft,
  Code2,
  File,
  Image as ImageIcon,
  Link2,
  Mail,
  HelpCircle,
} from 'lucide-react';
import type { FormatKind } from '@/entities/types';
import { cn } from '@/shared/lib/cn';

/** Props for the `FormatIcon` component. */
interface FormatIconProps {
  kind: FormatKind;
  className?: string;
}

/**
 * Renders the icon representing a clipboard entry's detected format type.
 */
export function FormatIcon({ kind, className }: FormatIconProps) {
  const cls = cn('h-4 w-4', className);
  switch (kind) {
    case 'code':
      return <Code2 className={cls} />;
    case 'url':
      return <Link2 className={cls} />;
    case 'email':
      return <Mail className={cls} />;
    case 'image':
      return <ImageIcon className={cls} />;
    case 'file_ref':
      return <File className={cls} />;
    case 'unsupported':
      return <HelpCircle className={cls} />;
    default:
      return <AlignLeft className={cls} />;
  }
}
