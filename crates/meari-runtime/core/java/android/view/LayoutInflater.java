/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import android.util.AttributeSet;
import dev.meari.android.Host;
import java.util.WeakHashMap;

/**
 * 화면 XML을 읽어 뷰를 만든다. 읽는 일은 런타임이 한다. 폰에서처럼 Context마다 하나이고
 * (from이 같은 것을 준다), 앱이 끼워 넣은 공장(Factory·Factory2)이 있으면 요소마다 먼저 공장에
 * 묻고, 공장이 null을 주면 런타임이 만든다.
 */
public class LayoutInflater {
    /** 요소 하나를 뷰로 만드는 데 끼어드는 것. null을 돌려주면 보통대로 만든다. */
    public interface Factory {
        View onCreateView(String name, Context context, AttributeSet attrs);
    }

    public interface Factory2 extends Factory {
        View onCreateView(View parent, String name, Context context, AttributeSet attrs);
    }

    /** 만들어도 되는 클래스인지 가리는 것: 받기만 한다. */
    public interface Filter {
        boolean onLoadClass(Class clazz);
    }

    private static final WeakHashMap<Context, LayoutInflater> INFLATERS =
            new WeakHashMap<Context, LayoutInflater>();

    private final Context context;
    private Factory factory;
    private Factory2 factory2;
    private Filter filter;
    /** 공장은 한 번만 끼울 수 있다. 베낀 것(cloneInContext)은 물려받은 공장 위에 한 번 더 끼울 수 있다. */
    private boolean factorySet;

    protected LayoutInflater(Context context) {
        this.context = context;
    }

    protected LayoutInflater(LayoutInflater original, Context newContext) {
        this.context = newContext;
        this.factory = original.factory;
        this.factory2 = original.factory2;
        this.filter = original.filter;
    }

    public static LayoutInflater from(Context context) {
        synchronized (INFLATERS) {
            LayoutInflater inflater = INFLATERS.get(context);
            if (inflater == null) {
                inflater = new LayoutInflater(context);
                INFLATERS.put(context, inflater);
            }
            return inflater;
        }
    }

    /** 런타임이 부른다: 이 Context에 공장을 끼운 LayoutInflater가 있으면 그것, 없으면 null. */
    static LayoutInflater withFactory(Context context) {
        synchronized (INFLATERS) {
            LayoutInflater inflater = INFLATERS.get(context);
            return inflater != null && (inflater.factory != null || inflater.factory2 != null)
                    ? inflater : null;
        }
    }

    /** 런타임이 요소마다 부른다: 공장이 만든 뷰, 또는 null. */
    View viaFactory(View parent, String name, AttributeSet attrs) {
        View view = null;
        if (factory2 != null) {
            view = factory2.onCreateView(parent, name, context, attrs);
        }
        if (view == null && factory != null) {
            view = factory.onCreateView(name, context, attrs);
        }
        return view;
    }

    public Context getContext() {
        return context;
    }

    public final Factory getFactory() {
        return factory != null ? factory : factory2;
    }

    public final Factory2 getFactory2() {
        return factory2;
    }

    public void setFactory(Factory factory) {
        if (factorySet) {
            throw new IllegalStateException("A factory has already been set on this LayoutInflater");
        }
        if (factory == null) {
            throw new NullPointerException("Given factory can not be null");
        }
        factorySet = true;
        if (this.factory == null && this.factory2 == null) {
            this.factory = factory;
        } else {
            merge(factory, null);
        }
    }

    public void setFactory2(Factory2 factory) {
        if (factorySet) {
            throw new IllegalStateException("A factory has already been set on this LayoutInflater");
        }
        if (factory == null) {
            throw new NullPointerException("Given factory can not be null");
        }
        factorySet = true;
        if (this.factory == null && this.factory2 == null) {
            this.factory2 = factory;
        } else {
            merge(factory, factory);
        }
    }

    /** 새 공장에 먼저 묻고, 뷰를 주지 않으면 물려받은 공장에 묻는다 (폰과 같은 차례). */
    private void merge(final Factory first, final Factory2 first2) {
        final Factory old = this.factory;
        final Factory2 old2 = this.factory2;
        this.factory = null;
        this.factory2 = new Factory2() {
            public View onCreateView(String name, Context context, AttributeSet attrs) {
                View view = first.onCreateView(name, context, attrs);
                if (view != null) {
                    return view;
                }
                return old2 != null ? old2.onCreateView(name, context, attrs)
                        : old.onCreateView(name, context, attrs);
            }

            public View onCreateView(View parent, String name, Context context,
                    AttributeSet attrs) {
                View view = first2 != null ? first2.onCreateView(parent, name, context, attrs)
                        : first.onCreateView(name, context, attrs);
                if (view != null) {
                    return view;
                }
                return old2 != null ? old2.onCreateView(parent, name, context, attrs)
                        : old.onCreateView(name, context, attrs);
            }
        };
    }

    public Filter getFilter() {
        return filter;
    }

    public void setFilter(Filter filter) {
        this.filter = filter;
    }

    public View inflate(int resource, ViewGroup root) {
        return inflate(resource, root, root != null);
    }

    /** attachToRoot가 참이면 만든 뷰를 root에 넣고 root를 돌려준다. */
    public View inflate(int resource, ViewGroup root, boolean attachToRoot) {
        View view = Host.inflateWith(context, resource,
                factory != null || factory2 != null ? this : null);
        if (root != null && attachToRoot) {
            root.addView(view);
            return root;
        }
        return view;
    }

    /** 이름으로 뷰를 만든다 (공장을 거치지 않는다). prefix는 꾸러미 이름("android.widget." 등). */
    public final View createView(String name, String prefix, AttributeSet attrs)
            throws ClassNotFoundException {
        String full = prefix != null ? prefix + name : name;
        try {
            Class<?> type = Class.forName(full);
            return (View) type.getConstructor(Context.class, AttributeSet.class)
                    .newInstance(context, attrs);
        } catch (ClassNotFoundException e) {
            throw e;
        } catch (Exception e) {
            throw new InflateException("Error inflating class " + full, e);
        }
    }

    public LayoutInflater cloneInContext(Context newContext) {
        return new LayoutInflater(this, newContext);
    }
}
