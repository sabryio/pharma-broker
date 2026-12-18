// Send Message Dialog Component
// Reusable dialog for composing and sending WhatsApp messages

import { useForm } from '@tanstack/react-form'
import { useRef, useState } from 'react'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Button } from '@/components/ui/button'
import { Textarea } from '@/components/ui/textarea'
import { Send, Loader2, AlertCircle, User, Phone } from 'lucide-react'
import { cn } from '@/lib/utils'
import { SendInput as sendSchema } from '@contract/contract'
import { firstIssue } from '@/lib/form'
import { useSendMessage } from '@/hooks/use-send-message'

interface SendMessageDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  recipientJid: string
  recipientName?: string
  /** Optional pre-filled message content */
  initialMessage?: string
  /** Optional context about the message (e.g., "Reply to raw message") */
  context?: string
  /** Accent color for styling */
  accentColor?: 'teal' | 'amber' | 'primary'
  /** Callback when message is sent successfully */
  onSuccess?: (messageId: string) => void
}

// Quick message templates
const quickTemplates = [
  { label: '🇪🇬 Ask about med', text: 'سلام عليكم كنت بسأل على (اسم الدواء)' },
  { label: '�� Ask availability', text: 'مرحباً، هل العرض ما زال متاحاً؟' },
  { label: '🇬🇧 Ask availability', text: 'Hello, is this still available?' },
  { label: '🇪🇬 Thank you', text: 'شكراً على العرض، سأتواصل معك قريباً.' },
  {
    label: '🇬🇧 Follow up',
    text: 'Hi, just following up on my previous message.',
  },
]

export function SendMessageDialog(props: SendMessageDialogProps) {
  // The body is keyed on the recipient and the draft it was opened with. A different recipient
  // therefore starts from a fresh form, which is the first thing painted, instead of the previous
  // draft being corrected a frame later by an effect - the shape of "the dialog opened on the last
  // pharmacy's text" that an effect reset only hides.
  return (
    <Dialog open={props.open} onOpenChange={props.onOpenChange}>
      <SendMessageDialogBody
        key={`${props.recipientJid}|${props.initialMessage}`}
        {...props}
      />
    </Dialog>
  )
}

function SendMessageDialogBody({
  onOpenChange,
  recipientJid,
  recipientName,
  initialMessage = '',
  context,
  accentColor = 'teal',
  onSuccess,
}: SendMessageDialogProps) {
  const [sendError, setSendError] = useState<string | null>(null)

  // One key per compose. A retry of this send - a slow network, a click that looked like it did
  // nothing, the same words typed again - reuses it, so the gateway answers with the first result
  // instead of sending a second message to the pharmacy. A new dialog is a new key: the body is
  // keyed per open, so opening it again is a different message by definition.
  const referenceId = useRef(`compose-${crypto.randomUUID()}`)

  // The dialog's own form: the recipient is carried in it so the contract's schema can check the
  // whole send rather than only the text.
  const form = useForm({
    defaultValues: { to: recipientJid, text: initialMessage },
    validators: { onChange: ({ value }) => firstIssue(sendSchema, value) },
    onSubmit: async ({ value }) => {
      setSendError(null)

      try {
        await sendMessageMutation.mutateAsync({
          recipient_jid: value.to,
          content: value.text.trim(),
          reference_id: referenceId.current,
        })
      } catch (failure) {
        setSendError(failure instanceof Error ? failure.message : 'The message could not be sent')
      }
    },
  })

  const displayName = recipientName || 'Contact'
  const displayJid = recipientJid?.split('@')[0] || recipientJid

  // Generate initials for avatar
  const initials = displayName
    .split(' ')
    .map((n) => n[0])
    .slice(0, 2)
    .join('')
    .toUpperCase()

  // Use the send message hook
  const sendMessageMutation = useSendMessage({
    onSuccess: (messageId) => {
      form.reset({ to: recipientJid, text: '' })
      setSendError(null)
      onOpenChange(false)
      onSuccess?.(messageId)
    },
    onError: (error) => {
      setSendError(error.message)
    },
  })

  const isSending = sendMessageMutation.isPending

  const accentStyles = {
    teal: {
      header: 'bg-linear-to-r from-teal/50 via-teal to-teal/50',
      avatar: 'bg-teal/20 text-teal',
      ring: 'focus:ring-teal/30 focus:border-teal/50',
      button: 'bg-teal hover:bg-teal/90',
      border: 'border-teal/30',
    },
    amber: {
      header: 'bg-linear-to-r from-amber/50 via-amber to-amber/50',
      avatar: 'bg-amber/20 text-amber',
      ring: 'focus:ring-amber/30 focus:border-amber/50',
      button: 'bg-amber hover:bg-amber/90',
      border: 'border-amber/30',
    },
    primary: {
      header: 'bg-linear-to-r from-primary/50 via-primary to-primary/50',
      avatar: 'bg-primary/20 text-primary',
      ring: 'focus:ring-primary/30 focus:border-primary/50',
      button: 'bg-primary hover:bg-primary/90',
      border: 'border-primary/30',
    },
  }

  const styles = accentStyles[accentColor]

  return (
    <DialogContent
        className={cn('sm:max-w-md overflow-hidden', styles.border)}
      >
        {/* Gradient header */}
        <div
          className={cn('absolute top-0 left-0 right-0 h-1', styles.header)}
        />

        <DialogHeader className="pt-2">
          <DialogTitle className="flex items-center gap-3">
            <div
              className={cn(
                'w-10 h-10 rounded-full flex items-center justify-center font-bold',
                styles.avatar,
              )}
            >
              {initials || <User className="w-5 h-5" />}
            </div>
            <div className="flex flex-col">
              <span>Message {displayName}</span>
              <div className="flex items-center gap-2 text-xs font-normal text-muted-foreground">
                <Phone className="w-3 h-3" />
                <span className="font-mono">{displayJid}</span>
                <span>• WhatsApp</span>
              </div>
            </div>
          </DialogTitle>
          <DialogDescription>
            {context ? (
              <span>{context}</span>
            ) : (
              <span>Compose your message below.</span>
            )}
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-4 py-4">
          <form.Field name="text">
            {(field) => (
              <div>
                <Textarea
                  placeholder="Type your message..."
                  value={field.state.value}
                  onChange={(event) => field.handleChange(event.target.value)}
                  onBlur={field.handleBlur}
                  className={cn('min-h-[120px] resize-none focus:ring-2', styles.ring)}
                  dir="auto"
                  onKeyDown={(event) => {
                    // Send on Ctrl+Enter or Cmd+Enter
                    if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
                      event.preventDefault()
                      void form.handleSubmit()
                    }
                  }}
                />
                {field.state.meta.isTouched && field.state.meta.errors.length > 0 && (
                  <p className="mt-1 text-xs text-destructive">{field.state.meta.errors[0]}</p>
                )}
              </div>
            )}
          </form.Field>

          {/* Quick message templates */}
          <div className="flex flex-wrap gap-2">
            {quickTemplates.map((template) => (
              <button
                key={template.label}
                onClick={() => form.setFieldValue('text', template.text)}
                className="text-xs px-2 py-1 rounded-full bg-secondary hover:bg-secondary/80 transition-colors"
              >
                {template.label}
              </button>
            ))}
          </div>

          {/* Character count */}
          <form.Subscribe selector={(state) => [state.values.text, state.canSubmit, state.isSubmitting] as const}>
            {([text, canSubmit, isSubmitting]) => (
              <div className="flex justify-between text-xs text-muted-foreground">
                <span>{text.length} / 4096 characters</span>
                {text.length > 4096 && <span className="text-destructive">Message too long</span>}
                <span className="sr-only">{canSubmit && !isSubmitting ? 'ready' : 'not ready'}</span>
              </div>
            )}
          </form.Subscribe>

          {/* Keyboard hint */}
          <div className="text-xs text-muted-foreground">
            Press{' '}
            <kbd className="px-1 py-0.5 rounded bg-muted text-[10px]">Ctrl</kbd>
            +
            <kbd className="px-1 py-0.5 rounded bg-muted text-[10px]">
              Enter
            </kbd>{' '}
            to send
          </div>

          {/* Error display */}
          {sendError && (
            <div className="flex items-center gap-2 p-3 rounded-lg bg-destructive/10 text-destructive text-sm">
              <AlertCircle className="w-4 h-4 shrink-0" />
              <p>{sendError}</p>
            </div>
          )}
        </div>

        <DialogFooter>
          <Button
            variant="outline"
            onClick={() => onOpenChange(false)}
            disabled={isSending}
          >
            Cancel
          </Button>
          <form.Subscribe selector={(state) => [state.canSubmit, state.values.text] as const}>
            {([canSubmit, text]) => (
              <Button
                onClick={() => void form.handleSubmit()}
                disabled={!canSubmit || isSending || !text.trim()}
                className={cn('gap-2 min-w-[120px]', styles.button)}
              >
                {isSending ? (
                  <>
                    <Loader2 className="w-4 h-4 animate-spin" />
                    Sending...
                  </>
                ) : (
                  <>
                    <Send className="w-4 h-4" />
                    Send
                  </>
                )}
              </Button>
            )}
          </form.Subscribe>
        </DialogFooter>
    </DialogContent>
  )
}
