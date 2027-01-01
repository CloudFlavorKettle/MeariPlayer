/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;

/** 오래 걸리는 일을 다른 스레드에서 하고, 결과는 main 스레드에서 받는 틀. */
public abstract class AsyncTask<Params, Progress, Result> {
    public enum Status {
        PENDING, RUNNING, FINISHED
    }

    private volatile Status status = Status.PENDING;
    private volatile boolean cancelled;
    private Thread worker;
    private Result result;

    protected abstract Result doInBackground(Params... params);

    protected void onPreExecute() {
    }

    protected void onPostExecute(Result result) {
    }

    protected void onProgressUpdate(Progress... values) {
    }

    protected void onCancelled(Result result) {
        onCancelled();
    }

    protected void onCancelled() {
    }

    public final Status getStatus() {
        return status;
    }

    public final boolean isCancelled() {
        return cancelled;
    }

    public final boolean cancel(boolean mayInterruptIfRunning) {
        if (status == Status.FINISHED || cancelled) {
            return false;
        }
        cancelled = true;
        if (mayInterruptIfRunning && worker != null) {
            worker.interrupt();
        }
        return true;
    }

    public final AsyncTask<Params, Progress, Result> execute(final Params... params) {
        if (status != Status.PENDING) {
            throw new IllegalStateException(status == Status.RUNNING
                    ? "Cannot execute task: the task is already running."
                    : "Cannot execute task: the task has already been executed "
                            + "(a task can be executed only once)");
        }
        status = Status.RUNNING;
        onPreExecute();
        worker = new Thread("AsyncTask") {
            @Override
            public void run() {
                final Result made = cancelled ? null : doInBackground(params);
                synchronized (AsyncTask.this) {
                    result = made;
                }
                Host.postToMain(new Runnable() {
                    public void run() {
                        if (cancelled) {
                            onCancelled(made);
                        } else {
                            onPostExecute(made);
                        }
                        status = Status.FINISHED;
                    }
                }, 0);
            }
        };
        worker.start();
        return this;
    }

    public final AsyncTask<Params, Progress, Result> executeOnExecutor(
            java.util.concurrent.Executor executor, Params... params) {
        return execute(params);
    }

    public static void execute(Runnable runnable) {
        new Thread(runnable, "AsyncTask").start();
    }

    /** 일이 끝날 때까지 기다렸다가 결과를 돌려준다. */
    public final Result get() throws InterruptedException {
        Thread thread = worker;
        if (thread != null) {
            thread.join();
        }
        synchronized (this) {
            return result;
        }
    }

    protected final void publishProgress(final Progress... values) {
        if (!cancelled) {
            Host.postToMain(new Runnable() {
                public void run() {
                    onProgressUpdate(values);
                }
            }, 0);
        }
    }
}
