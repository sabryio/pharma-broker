import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, CheckCircle2, Clock, Loader2, Server } from 'lucide-react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { useAiHealth } from '@/hooks/use-ai-health'
import { cn } from '@/lib/utils'
import type { AiHealth } from '@/api/ai-health'
import { formatDateTime } from '@/lib/format'
import { readingSourceLabel } from '@/lib/status'

export const Route = createFileRoute('/ai-health')({
  component: AiHealthDashboard,
})

const STATE_TEXT: Record<AiHealth['state'], string> = {
  no_model: 'No model configured',
  failing: 'The last read failed',
  idle: 'No messages read yet',
  answering: 'Reading messages',
}

const STATE_NOTE: Record<AiHealth['state'], string> = {
  // Written for the pharmacist, not for whoever wrote the code: there is no Settings screen for
  // the model yet, so naming an environment variable here would be an instruction they cannot take.
  // A card that says something is missing has to agree with every figure below it: the model name and
  // the last reading stay on the page, so the sentence has to place them in time rather than deny them.
  no_model:
    'No model is configured now, so nothing new will be read. Messages still arrive and are stored. The figures below are from readings made earlier, by a model that is no longer configured.',
  failing: 'The last message could not be read. The error is below.',
  idle: 'Nothing has been read yet. The state below fills in as messages arrive.',
  answering: 'A model is configured and the last message was read.',
}

function AiHealthDashboard() {
  const { data, isLoading, error } = useAiHealth()

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">AI Health</h1>
          <p className="text-muted-foreground">
            Whether messages are being read, and whether a model is doing it
          </p>
        </div>

        {isLoading ? (
          <div className="glass-card flex h-48 items-center justify-center rounded-xl">
            <Loader2 className="h-8 w-8 animate-spin text-teal" />
          </div>
        ) : error || !data ? (
          <div className="glass-card flex h-48 flex-col items-center justify-center gap-3 rounded-xl">
            <AlertCircle className="h-10 w-10 text-destructive" />
            <p className="text-muted-foreground">
              {error instanceof Error ? error.message : 'Could not read the health of the reader'}
            </p>
          </div>
        ) : (
          <>
            <div
              className={cn(
                'glass-card rounded-xl p-6',
                data.state === 'no_model' && 'border-amber/50',
                data.state === 'failing' && 'border-destructive/50',
              )}
            >
              <div className="flex items-center gap-3">
                {data.state === 'answering' ? (
                  <CheckCircle2 className="h-6 w-6 text-emerald" />
                ) : (
                  <AlertCircle className="h-6 w-6 text-amber" />
                )}
                <h2 className="text-lg font-semibold text-foreground">
                  {STATE_TEXT[data.state]}
                </h2>
              </div>
              <p className="mt-2 text-sm text-muted-foreground">{STATE_NOTE[data.state]}</p>
            </div>

            {data.queue.stalled && (
              <div className="glass-card rounded-xl border-destructive/50 p-6">
                <div className="flex items-center gap-3">
                  <AlertCircle className="h-6 w-6 text-destructive" />
                  <h2 className="text-lg font-semibold text-foreground">Nothing is reading the queue</h2>
                </div>
                <p className="mt-2 text-sm text-muted-foreground">
                  No queue worker is running, so deliveries will be stored and not read. A reading has
                  been waiting more than two minutes. Whoever installed this system has to start the
                  worker - until then every message arrives, is stored, and produces nothing.
                </p>
              </div>
            )}

            <div className="grid gap-4 md:grid-cols-2">
              <div className="glass-card rounded-xl p-6">
                <div className="flex items-center gap-2 text-muted-foreground">
                  <Server className="h-4 w-4" />
                  <span className="text-sm font-medium">Model</span>
                </div>
                <p className="mt-2 text-lg font-semibold text-foreground">{data.model}</p>
                <p className="text-xs text-muted-foreground">
                  {data.configured ? 'configured' : 'not configured'} · prompt version{' '}
                  {data.prompt_version}
                </p>
              </div>

              <div className="glass-card rounded-xl p-6">
                <div className="flex items-center gap-2 text-muted-foreground">
                  <Clock className="h-4 w-4" />
                  <span className="text-sm font-medium">Last success</span>
                </div>
                {data.last_success ? (
                  <>
                    <p className="mt-2 text-lg font-semibold text-foreground">
                      {data.last_success.medication_name}
                    </p>
                    <p className="text-xs text-muted-foreground">
                      {readingSourceLabel(data.last_success.source)} · {formatDateTime(data.last_success.created_at)}
                    </p>
                  </>
                ) : (
                  <p className="mt-2 text-lg font-semibold text-amber">Never</p>
                )}
              </div>
            </div>

            <div className="glass-card rounded-xl p-6">
              <h3 className="text-sm font-medium text-muted-foreground">Last attempt</h3>
              {data.last_attempt ? (
                <dl className="mt-3 grid gap-2 text-sm sm:grid-cols-2">
                  <div>
                    <dt className="text-muted-foreground">Reader</dt>
                    <dd className="text-foreground">{data.last_attempt.source ?? 'unknown'}</dd>
                  </div>
                  <div>
                    <dt className="text-muted-foreground">Found</dt>
                    <dd className="text-foreground">
                      {data.last_attempt.medication_name ?? 'nothing'}
                    </dd>
                  </div>
                  <div>
                    <dt className="text-muted-foreground">When</dt>
                    <dd className="text-foreground">{formatDateTime(data.last_attempt.created_at)}</dd>
                  </div>
                  <div>
                    <dt className="text-muted-foreground">Error</dt>
                    <dd className={cn(data.last_attempt.error ? 'text-destructive' : 'text-foreground')}>
                      {data.last_attempt.error ?? 'none'}
                    </dd>
                  </div>
                </dl>
              ) : (
                <p className="mt-2 text-sm text-muted-foreground">
                  No message has been read yet.
                </p>
              )}
            </div>
          </>
        )}
      </div>
    </DashboardLayout>
  )
}
