/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Loader;
import android.os.Bundle;
import java.util.WeakHashMap;

/**
 * 화면(또는 조각)의 Loader들을 맡는 곳. 번호마다 Loader 하나를 만들어 시작하고, 자료가 오면
 * 앱에 알린다. 화면이 멈추고 다시 시작할 때 Loader를 멈추고 잇는 일은 하지 않는다.
 */
public abstract class LoaderManager {
    public interface LoaderCallbacks<D> {
        Loader<D> onCreateLoader(int id, Bundle args);

        void onLoadFinished(Loader<D> loader, D data);

        void onLoaderReset(Loader<D> loader);
    }

    private static final WeakHashMap<Object, LoaderManager> MANAGERS =
            new WeakHashMap<Object, LoaderManager>();

    /** 런타임과 조각이 부른다: 이 화면(또는 조각)의 것. */
    public static LoaderManager of(Object owner) {
        synchronized (MANAGERS) {
            LoaderManager manager = MANAGERS.get(owner);
            if (manager == null) {
                manager = new Impl();
                MANAGERS.put(owner, manager);
            }
            return manager;
        }
    }

    public abstract <D> Loader<D> initLoader(int id, Bundle args, LoaderCallbacks<D> callback);

    public abstract <D> Loader<D> restartLoader(int id, Bundle args,
            LoaderCallbacks<D> callback);

    public abstract void destroyLoader(int id);

    public abstract <D> Loader<D> getLoader(int id);

    public static void enableDebugLogging(boolean enabled) {
    }

    private static final class Impl extends LoaderManager {
        private final android.util.SparseArray<Loader> loaders =
                new android.util.SparseArray<Loader>();
        private final android.util.SparseArray<LoaderCallbacks> callbacks =
                new android.util.SparseArray<LoaderCallbacks>();
        private final android.util.SparseArray<Object[]> last =
                new android.util.SparseArray<Object[]>();

        public <D> Loader<D> initLoader(final int id, Bundle args,
                LoaderCallbacks<D> callback) {
            Loader<D> have = loaders.get(id);
            callbacks.put(id, callback);
            if (have != null) {
                // 이미 자료가 와 있으면 새로 맡은 쪽에 바로 알린다.
                Object[] data = last.get(id);
                if (data != null) {
                    callback.onLoadFinished(have, (D) data[0]);
                }
                return have;
            }
            return start(id, args, callback);
        }

        private <D> Loader<D> start(final int id, Bundle args, LoaderCallbacks<D> callback) {
            Loader<D> made = callback.onCreateLoader(id, args);
            if (made == null) {
                throw new IllegalArgumentException("Object returned from onCreateLoader must not be null");
            }
            loaders.put(id, made);
            made.registerListener(id, new Loader.OnLoadCompleteListener<D>() {
                public void onLoadComplete(Loader<D> loader, D data) {
                    if (loaders.get(id) != loader) {
                        return;
                    }
                    last.put(id, new Object[] {data});
                    LoaderCallbacks<D> target = callbacks.get(id);
                    if (target != null) {
                        target.onLoadFinished(loader, data);
                    }
                }
            });
            made.startLoading();
            return made;
        }

        public <D> Loader<D> restartLoader(int id, Bundle args, LoaderCallbacks<D> callback) {
            destroyLoader(id);
            callbacks.put(id, callback);
            return start(id, args, callback);
        }

        public void destroyLoader(int id) {
            Loader old = loaders.get(id);
            if (old == null) {
                return;
            }
            LoaderCallbacks target = callbacks.get(id);
            loaders.remove(id);
            callbacks.remove(id);
            boolean had = last.get(id) != null;
            last.remove(id);
            if (had && target != null) {
                target.onLoaderReset(old);
            }
            old.reset();
        }

        public <D> Loader<D> getLoader(int id) {
            return loaders.get(id);
        }
    }
}
