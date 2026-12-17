import { Bar, BarChart, CartesianGrid, Legend, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts'

interface SeriesChartProps {
  /** Fourteen days, oldest first, as the server bucketed them in the shop's own days. */
  days: { date: string; offers: number; requests: number }[]
}

/**
 * Offers and requests per day.
 *
 * The days are the server's, already bucketed in the shop's zone, so this draws what it is handed and
 * computes nothing: a chart that did its own date maths would disagree with the counts beside it the
 * first time a day crossed midnight in Cairo. The axis shows day and month, not the raw date.
 */
export function SeriesChart({ days }: SeriesChartProps) {
  // A small shop counts in single digits, where an automatic axis rounds 1.5 and 2.5 to the same
  // label and shows "2, 2, 3". Whole-number ticks up to six days of counting, then let it choose.
  const highest = Math.max(0, ...days.map((day) => Math.max(day.offers, day.requests)))
  const ticks = highest <= 6 ? Array.from({ length: highest + 1 }, (_, count) => count) : undefined

  const data = days.map((day) => ({
    ...day,
    label: day.date.slice(5).replace('-', '/'),
  }))

  return (
    <div className="h-[260px] w-full">
      <ResponsiveContainer width="100%" height="100%">
        <BarChart data={data} margin={{ top: 8, right: 8, left: -18, bottom: 0 }}>
          <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--border))" vertical={false} />
          <XAxis dataKey="label" tick={{ fontSize: 11, fill: 'hsl(var(--muted-foreground))' }} tickLine={false} />
          <YAxis
            allowDecimals={false}
            ticks={ticks}
            tick={{ fontSize: 11, fill: 'hsl(var(--muted-foreground))' }}
            tickLine={false}
            axisLine={false}
          />
          <Tooltip
            contentStyle={{
              background: 'hsl(var(--card))',
              border: '1px solid hsl(var(--border))',
              borderRadius: 8,
              fontSize: 12,
            }}
          />
          <Legend wrapperStyle={{ fontSize: 12 }} />
          <Bar dataKey="offers" name="Offers" fill="hsl(183, 100%, 45%)" radius={[3, 3, 0, 0]} />
          <Bar dataKey="requests" name="Requests" fill="hsl(38, 92%, 55%)" radius={[3, 3, 0, 0]} />
        </BarChart>
      </ResponsiveContainer>
    </div>
  )
}
