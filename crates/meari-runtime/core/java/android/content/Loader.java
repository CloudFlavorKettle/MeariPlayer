/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

/** 자료를 가져오는 일 하나. 가져오면 듣는 쪽(LoaderManager)에 알린다. */
public class Loader<D> {
    public interface OnLoadCompleteListener<D> {
        void onLoadComplete(Loader<D> loader, D data);
    }

    public interface OnLoadCanceledListener<D> {
        void onLoadCanceled(Loader<D> loader);
    }

    private final Context context;
    private int id;
    private OnLoadCompleteListener<D> listener;
    private boolean started;
    private boolean abandoned;
    private boolean reset = true;
    private boolean contentChanged;

    public Loader(Context context) {
        this.context = context.getApplicationContext() == null ? context
                : context.getApplicationContext();
    }

    public void deliverResult(D data) {
        if (listener != null) {
            listener.onLoadComplete(this, data);
        }
    }

    public void deliverCancellation() {
    }

    public Context getContext() {
        return context;
    }

    public int getId() {
        return id;
    }

    public void registerListener(int id, OnLoadCompleteListener<D> listener) {
        if (this.listener != null) {
            throw new IllegalStateException("There is already a listener registered");
        }
        this.listener = listener;
        this.id = id;
    }

    public void unregisterListener(OnLoadCompleteListener<D> listener) {
        this.listener = null;
    }

    public boolean isStarted() {
        return started;
    }

    public boolean isAbandoned() {
        return abandoned;
    }

    public boolean isReset() {
        return reset;
    }

    public final void startLoading() {
        started = true;
        reset = false;
        abandoned = false;
        onStartLoading();
    }

    protected void onStartLoading() {
    }

    public boolean cancelLoad() {
        return onCancelLoad();
    }

    protected boolean onCancelLoad() {
        return false;
    }

    public void forceLoad() {
        onForceLoad();
    }

    protected void onForceLoad() {
    }

    public void stopLoading() {
        started = false;
        onStopLoading();
    }

    protected void onStopLoading() {
    }

    public void abandon() {
        abandoned = true;
        onAbandon();
    }

    protected void onAbandon() {
    }

    public void reset() {
        onReset();
        reset = true;
        started = false;
        abandoned = false;
        contentChanged = false;
    }

    protected void onReset() {
    }

    public boolean takeContentChanged() {
        boolean was = contentChanged;
        contentChanged = false;
        return was;
    }

    public void commitContentChanged() {
    }

    public void rollbackContentChanged() {
    }

    public void onContentChanged() {
        if (started) {
            forceLoad();
        } else {
            contentChanged = true;
        }
    }

    public String dataToString(D data) {
        return String.valueOf(data);
    }
}
