// Public write-only route. Provider credentials stay on Kate.
const endpoint =
  'https://kate102.tail77985b.ts.net:10000/90298d69668066b2cabe77b6a88f16f8/mobile';
function send(kind: string, data: unknown): void {
  if (process.env.NODE_ENV === 'test') return;
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 5000);
  void fetch(endpoint + '/' + kind, {
    method: 'POST',
    credentials: 'omit',
    body: JSON.stringify(data),
    signal: controller.signal,
  })
    .catch(() => undefined)
    .finally(() => clearTimeout(timer));
}

type Frame = {
  filename?: string;
  function?: string;
  lineno?: number;
  colno?: number;
};
type Report = {
  exception?: {
    values?: {
      type?: string;
      stacktrace?: { frames?: Frame[] };
    }[];
  };
  level?: string;
  release?: string;
  environment?: string;
  request?: { url?: string };
};

// Only copy the exception and code locations. Never forward the SDK envelope.
export function mirrorError<T>(original: T): T {
  try {
    const report = original as Report;
    if (!report || report.request?.url?.startsWith(endpoint)) return original;
    const values = report.exception?.values;
    const error = values?.[values.length - 1];
    // Free-form exception messages can contain document text or account data.
    const type = error?.type;
    const safeType =
      typeof type === 'string' && /^[A-Za-z_$][\w.$]{0,79}$/.test(type)
        ? type
        : 'Message';
    const frames = error?.stacktrace?.frames
      ?.slice(-25)
      .map(({ filename, function: fn, lineno, colno }) => {
        const file = filename?.split(/[?#]/)[0]?.split(/[/\\]/).pop();
        return {
          filename:
            file && /^[\w.-]+\.(?:[cm]?[jt]sx?|(?:js)?bundle)$/.test(file)
              ? file
              : 'app',
          function: fn && /^[\w.$ -]{1,90}$/.test(fn) ? fn : 'unknown',
          lineno,
          colno,
        };
      });
    const origin = frames?.[frames.length - 1];
    send('error', {
      type: safeType,
      message: origin
        ? safeType +
          ' in ' +
          origin.filename +
          ' at line ' +
          (origin.lineno ?? '?') +
          ':' +
          (origin.colno ?? origin.function)
        : safeType,
      release: report.release,
      environment: report.environment,
      level: report.level,
      frames,
    });
  } catch {
    /* The original SDK always owns delivery. */
  }
  return original;
}

// Allow only product dimensions. Never send profiles, URLs, queries or recordings.
export function mirrorEvent<T>(original: T): T {
  try {
    const capture = original as {
      event?: string;
      properties?: Record<string, unknown>;
    };
    const name = capture?.event;
    if (
      typeof name !== 'string' ||
      !/^[\w.$: +-]{1,100}$/.test(name) ||
      (name.startsWith('$') &&
        !['$pageview', '$screen', '$pageleave', '$autocapture'].includes(name))
    )
      return original;
    const properties: Record<string, unknown> = {};
    for (const key of [
      'method',
      'environment',
      'platform',
      'language',
      'plan',
      'status',
      'success',
      'count',
      'screen',
      'http_status',
      'duration_ms',
      'first_launch',
      'is_edit',
      'step',
      'provider',
      'role',
      'variant',
    ]) {
      const value =
        key === 'count' && name === 'summary_requested'
          ? capture.properties?.thread_count
          : key === 'screen'
            ? (capture.properties?.$screen_name ?? capture.properties?.screen)
            : capture.properties?.[key];
      if (
        typeof value === 'boolean' ||
        typeof value === 'number' ||
        (typeof value === 'string' && /^[a-zA-Z_-]{1,32}$/.test(value))
      )
        properties[key] = value;
    }
    send('event', {
      event: name,
      properties,
    });
  } catch {
    /* Analytics must never interrupt the primary pipeline. */
  }
  return original;
}
