import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ApiErrorView } from "./api";

export type { UnlistenFn };

export interface BackgroundJobProgress {
  jobId: string;
  message: string;
  current?: number;
  total?: number;
}

export interface BackgroundJobFinished {
  jobId: string;
}

export interface BackgroundJobFailed {
  jobId: string;
  error: ApiErrorView;
}

interface BackgroundJobControllerOptions<TResult> {
  activeJobId: () => string | null;
  completingJobId: () => string | null;
  completionRequested: () => boolean;
  errorCode: (value: unknown) => string | undefined;
  errorMessage: (value: unknown) => string;
  finalizingMessage: string;
  fetchResult: (jobId: string) => Promise<TResult>;
  isLoading: () => boolean;
  onResult: (result: TResult) => Promise<void> | void;
  pollIntervalMs?: number;
  runningErrorCode: string;
  setActiveJobId: (jobId: string | null) => void;
  setCompletingJobId: (jobId: string | null) => void;
  setCompletionRequested: (requested: boolean) => void;
  setError: (message: string | null) => void;
  setLoading: (loading: boolean) => void;
  setStage: (stage: string) => void;
}

export interface BackgroundJobController<TResult> {
  activate: (jobId: string) => void;
  begin: (initialStage: string) => void;
  clear: () => void;
  complete: (jobId: string, ignoreRunning?: boolean) => Promise<void>;
  fail: (value: unknown) => void;
  failed: (event: BackgroundJobFailed) => void;
  finished: (event: BackgroundJobFinished) => void;
  progress: (progress: BackgroundJobProgress) => void;
  stage: (stage: string) => void;
}

export function createBackgroundJobController<TResult>(
  options: BackgroundJobControllerOptions<TResult>
): BackgroundJobController<TResult> {
  const pollIntervalMs = options.pollIntervalMs ?? 750;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;

  const clearRetryTimer = () => {
    if (retryTimer !== null) {
      clearTimeout(retryTimer);
      retryTimer = null;
    }
  };

  const scheduleResultRetry = (jobId: string) => {
    clearRetryTimer();
    retryTimer = setTimeout(() => {
      retryTimer = null;
      if (options.isLoading() && options.activeJobId() === jobId) {
        void controller.complete(jobId, true);
      }
    }, pollIntervalMs);
  };

  const clear = () => {
    clearRetryTimer();
    options.setLoading(false);
    options.setActiveJobId(null);
    options.setCompletingJobId(null);
    options.setCompletionRequested(false);
    options.setStage("");
  };

  const fail = (value: unknown) => {
    options.setError(options.errorMessage(value));
    clear();
  };

  const controller: BackgroundJobController<TResult> = {
    activate(jobId) {
      options.setActiveJobId(jobId);
    },

    begin(initialStage) {
      clearRetryTimer();
      options.setLoading(true);
      options.setActiveJobId(null);
      options.setCompletingJobId(null);
      options.setCompletionRequested(false);
      options.setStage(initialStage);
      options.setError(null);
    },

    clear,

    async complete(jobId, ignoreRunning = false) {
      if (!options.isLoading() || jobId !== options.activeJobId()) {
        return;
      }
      clearRetryTimer();
      if (options.completingJobId() === jobId) {
        options.setCompletionRequested(true);
        return;
      }

      options.setCompletingJobId(jobId);
      try {
        if (!ignoreRunning) {
          options.setStage(options.finalizingMessage);
        }
        const result = await options.fetchResult(jobId);
        options.setStage(options.finalizingMessage);
        await options.onResult(result);
        clear();
      } catch (caught) {
        if (ignoreRunning && options.errorCode(caught) === options.runningErrorCode) {
          scheduleResultRetry(jobId);
          return;
        }
        fail(caught);
      } finally {
        const shouldRetry =
          options.completionRequested() && options.isLoading() && options.activeJobId() === jobId;
        options.setCompletionRequested(false);
        options.setCompletingJobId(null);
        if (shouldRetry) {
          void controller.complete(jobId);
        }
      }
    },

    fail,

    failed(event) {
      if (!options.isLoading() || event.jobId !== options.activeJobId()) {
        return;
      }
      fail(event.error);
    },

    finished(event) {
      if (!options.isLoading() || event.jobId !== options.activeJobId()) {
        return;
      }
      void controller.complete(event.jobId);
    },

    progress(progress) {
      if (!options.isLoading() || progress.jobId !== options.activeJobId()) {
        return;
      }
      options.setStage(progressText(progress));
    },

    stage(stage) {
      options.setStage(stage);
    }
  };

  return controller;
}

export function listenToBackgroundJobEvents(config: {
  controller: Pick<BackgroundJobController<unknown>, "failed" | "finished" | "progress">;
  failedEvent: string;
  finishedEvent: string;
  progressEvent: string;
}): Promise<UnlistenFn>[] {
  return [
    listen<BackgroundJobProgress>(config.progressEvent, (event) => {
      config.controller.progress(event.payload);
    }),
    listen<BackgroundJobFinished>(config.finishedEvent, (event) => {
      config.controller.finished(event.payload);
    }),
    listen<BackgroundJobFailed>(config.failedEvent, (event) => {
      config.controller.failed(event.payload);
    })
  ];
}

export function cleanupBackgroundJobListeners(unlistenPromises: Promise<UnlistenFn>[]) {
  for (const unlistenPromise of unlistenPromises) {
    void unlistenPromise.then((unlisten) => unlisten());
  }
}

function progressText(progress: BackgroundJobProgress): string {
  if (progress.current !== undefined && progress.total !== undefined) {
    return `${progress.message} (${progress.current}/${progress.total})`;
  }
  return progress.message;
}
