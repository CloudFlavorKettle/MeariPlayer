/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.os.Handler;
import android.os.Looper;

/** 자료를 다른 스레드에서 가져오는 Loader. 가져온 것은 메인 스레드에서 알린다. */
public abstract class AsyncTaskLoader<D> extends Loader<D> {
    private int run;

    public AsyncTaskLoader(Context context) {
        super(context);
    }

    public abstract D loadInBackground();

    protected D onLoadInBackground() {
        return loadInBackground();
    }

    protected void onForceLoad() {
        final int mine = ++run;
        final Handler main = new Handler(Looper.getMainLooper());
        new Thread(new Runnable() {
            public void run() {
                final D data = onLoadInBackground();
                main.post(new Runnable() {
                    public void run() {
                        if (mine != run || isAbandoned()) {
                            onCanceled(data);
                        } else {
                            deliverResult(data);
                        }
                    }
                });
            }
        }, "AsyncTaskLoader").start();
    }

    protected boolean onCancelLoad() {
        run++;
        return true;
    }

    public void onCanceled(D data) {
    }

    public void cancelLoadInBackground() {
    }

    public boolean isLoadInBackgroundCanceled() {
        return false;
    }

    public void setUpdateThrottle(long delayMS) {
    }
}
