/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.view.LayoutInflater;
import android.view.Menu;
import android.view.MenuInflater;
import android.view.MenuItem;
import android.view.View;
import android.view.ViewGroup;
import java.util.ArrayList;
import java.util.HashMap;

/**
 * 조각 관리자의 실제 내용. 화면마다 하나씩 있고(조각 안의 조각을 위한 것은 조각마다 하나),
 * 런타임이 화면의 생명주기를 알려 주면 조각들을 그 상태로 옮긴다.
 */
public final class FragmentManagerImpl extends FragmentManager {
    /** 화면마다의 관리자. 화면이 닫히면 뺀다. */
    private static final HashMap<Activity, FragmentManagerImpl> MANAGERS =
            new HashMap<Activity, FragmentManagerImpl>();
    /** 화면마다 지금까지 와 있는 상태 (관리자가 아직 없는 화면의 것도 적어 둔다). */
    private static final HashMap<Activity, Integer> STATES = new HashMap<Activity, Integer>();

    final Activity activity;
    /** 조각 안의 조각을 맡은 관리자이면 그 바깥 조각. */
    final Fragment parent;
    /** 지금 붙어 있는 조각들 (넣은 순서). */
    final ArrayList<Fragment> added = new ArrayList<Fragment>();
    /** 아는 조각 모두 (자리 = 조각의 번호. 빠진 자리는 null). */
    private final ArrayList<Fragment> active = new ArrayList<Fragment>();
    private final ArrayList<BackStackRecord> pending = new ArrayList<BackStackRecord>();
    private final ArrayList<BackStackRecord> backStack = new ArrayList<BackStackRecord>();
    private final ArrayList<OnBackStackChangedListener> listeners =
            new ArrayList<OnBackStackChangedListener>();
    private int state = Fragment.INITIALIZING;
    private int nextIndex;
    private boolean executing;
    private boolean posted;
    private boolean destroyed;

    FragmentManagerImpl(Activity activity, Fragment parent) {
        this.activity = activity;
        this.parent = parent;
    }

    // ---- 런타임이 부르는 것 ----

    /** 화면의 조각 관리자 (없으면 만든다). `Activity.getFragmentManager()`. */
    public static FragmentManagerImpl of(Activity activity) {
        FragmentManagerImpl manager = MANAGERS.get(activity);
        if (manager == null) {
            manager = new FragmentManagerImpl(activity, null);
            // 화면이 이미 떠 있는 뒤에 처음 찾은 것이면, 화면이 와 있는 상태에서 시작한다.
            Integer reached = STATES.get(activity);
            if (reached != null) {
                manager.state = reached.intValue();
            }
            MANAGERS.put(activity, manager);
        }
        return manager;
    }

    /** 화면이 이 상태가 됐다. 조각들을 따라 옮긴다. */
    public static void dispatch(Activity activity, int state) {
        FragmentManagerImpl manager = MANAGERS.get(activity);
        if (state == Fragment.INITIALIZING) {
            STATES.remove(activity);
        } else {
            STATES.put(activity, Integer.valueOf(state));
        }
        if (manager == null) {
            return;
        }
        manager.moveTo(state);
        if (state == Fragment.INITIALIZING) {
            manager.destroyed = true;
            MANAGERS.remove(activity);
        }
    }

    /** 뒤로 가기: 쌓아 둔 바꾸기가 있으면 하나 되돌리고 true. */
    public static boolean back(Activity activity) {
        FragmentManagerImpl manager = MANAGERS.get(activity);
        return manager != null && manager.popBackStackImmediate();
    }

    /** 다른 화면이 돌려준 결과가 조각의 것이면 그 조각에 주고 true. */
    public static boolean result(Activity activity, int request, int code, Intent data) {
        int index = (request >> 16) - 1;
        if (index < 0) {
            return false;
        }
        FragmentManagerImpl manager = MANAGERS.get(activity);
        if (manager != null && index < manager.active.size()
                && manager.active.get(index) != null) {
            manager.active.get(index).onActivityResult(request & 0xffff, code, data);
        }
        return true;
    }

    /** 조각들이 옵션 메뉴에 항목을 더하게 한다. 더한 조각이 있으면 true. */
    public static boolean createMenu(Activity activity, Menu menu) {
        FragmentManagerImpl manager = MANAGERS.get(activity);
        boolean any = false;
        if (manager != null) {
            MenuInflater inflater = new MenuInflater(activity);
            for (int i = 0; i < manager.added.size(); i++) {
                Fragment f = manager.added.get(i);
                if (f.mHasMenu && f.mMenuVisible && !f.mHidden) {
                    f.onCreateOptionsMenu(menu, inflater);
                    any = true;
                }
            }
        }
        return any;
    }

    public static void prepareMenu(Activity activity, Menu menu) {
        FragmentManagerImpl manager = MANAGERS.get(activity);
        if (manager != null) {
            for (int i = 0; i < manager.added.size(); i++) {
                Fragment f = manager.added.get(i);
                if (f.mHasMenu && f.mMenuVisible && !f.mHidden) {
                    f.onPrepareOptionsMenu(menu);
                }
            }
        }
    }

    /** 화면이 받지 않은 메뉴 항목을 조각들에 물어본다. */
    public static boolean menuItem(Activity activity, MenuItem item) {
        FragmentManagerImpl manager = MANAGERS.get(activity);
        if (manager != null) {
            for (int i = 0; i < manager.added.size(); i++) {
                Fragment f = manager.added.get(i);
                if (f.mHasMenu && f.mMenuVisible && !f.mHidden && f.onOptionsItemSelected(item)) {
                    return true;
                }
            }
        }
        return false;
    }

    /** 화면 XML의 fragment 요소: 조각을 만들고 그 뷰를 돌려준다. */
    public static View inflate(Context context, String name, int id, String tag) {
        if (!(context instanceof Activity)) {
            throw new IllegalStateException("fragment 요소는 화면(Activity) 안에서만 쓸 수 있습니다");
        }
        Activity activity = (Activity) context;
        FragmentManagerImpl manager = of(activity);
        Fragment f = id != 0 ? manager.findFragmentById(id) : null;
        if (f == null && tag != null) {
            f = manager.findFragmentByTag(tag);
        }
        if (f == null) {
            f = Fragment.instantiate(context, name);
            f.mFromLayout = true;
            f.mFragmentId = id;
            f.mTag = tag;
            manager.addFragment(f);
        }
        manager.moveFragment(f, Fragment.CREATED);
        if (f.mView == null) {
            f.beforeCreateView();
            f.mView = f.onCreateView(LayoutInflater.from(activity), null, null);
            if (f.mView == null) {
                throw new IllegalStateException("Fragment " + name + " did not create a view.");
            }
            f.onViewCreated(f.mView, null);
        }
        if (id != 0) {
            f.mView.setId(id);
        }
        return f.mView;
    }

    // ---- 상태 옮기기 ----

    /** 이 관리자의 상태를 바꾸고 조각들을 따라 옮긴다. */
    void moveTo(int newState) {
        state = newState;
        runPending();
        moveAll();
    }

    /** 조각이 지금 있어야 할 상태. */
    private int target(Fragment f) {
        int wanted;
        if (f.mAdded) {
            wanted = Fragment.RESUMED;
        } else if (f.mDetached || f.mBackStackNesting > 0) {
            // 떼어 둔 조각과 되돌리면 돌아올 조각은 뷰만 없앤 채로 남는다.
            wanted = Fragment.CREATED;
        } else {
            wanted = Fragment.INITIALIZING;
        }
        return Math.min(wanted, state);
    }

    void moveAll() {
        ArrayList<Fragment> all = new ArrayList<Fragment>(active);
        // 물러나는 조각들을 먼저 내리고, 그다음에 들어오는 조각들을 올린다.
        for (int i = 0; i < all.size(); i++) {
            Fragment f = all.get(i);
            if (f != null && target(f) < f.mState) {
                moveFragment(f, target(f));
            }
        }
        for (int i = 0; i < all.size(); i++) {
            Fragment f = all.get(i);
            if (f == null) {
                continue;
            }
            moveFragment(f, target(f));
            if (!f.mAdded && !f.mDetached && f.mBackStackNesting == 0 && f.mIndex >= 0) {
                active.set(f.mIndex, null);
                f.mIndex = -1;
                f.mFragmentManager = null;
            }
        }
    }

    void moveFragment(Fragment f, int newState) {
        if (f.mState < newState) {
            if (f.mState < Fragment.CREATED && newState >= Fragment.CREATED) {
                f.mActivity = activity;
                f.mFragmentManager = this;
                f.mParent = parent;
                f.onAttach((Context) activity);
                f.onCreate(null);
                f.mState = Fragment.CREATED;
            }
            if (f.mState < Fragment.ACTIVITY_CREATED && newState >= Fragment.ACTIVITY_CREATED) {
                if (!f.mFromLayout) {
                    ViewGroup container = null;
                    if (f.mContainerId != 0) {
                        View found = parent != null
                                ? (parent.mView == null
                                        ? null : parent.mView.findViewById(f.mContainerId))
                                : activity.findViewById(f.mContainerId);
                        if (!(found instanceof ViewGroup)) {
                            throw new IllegalArgumentException("No view found for id 0x"
                                    + Integer.toHexString(f.mContainerId) + " for fragment "
                                    + f);
                        }
                        container = (ViewGroup) found;
                    }
                    f.mContainer = container;
                    f.beforeCreateView();
                    f.mView = f.onCreateView(LayoutInflater.from(activity), container, null);
                    if (f.mView != null) {
                        if (container != null) {
                            container.addView(f.mView);
                        }
                        if (f.mHidden) {
                            f.mView.setVisibility(View.GONE);
                        }
                        f.onViewCreated(f.mView, null);
                    }
                }
                f.onActivityCreated(null);
                f.onViewStateRestored(null);
                f.mState = Fragment.ACTIVITY_CREATED;
            }
            if (f.mState < Fragment.STARTED && newState >= Fragment.STARTED) {
                f.onStart();
                f.mState = Fragment.STARTED;
            }
            if (f.mState < Fragment.RESUMED && newState >= Fragment.RESUMED) {
                f.onResume();
                f.mState = Fragment.RESUMED;
            }
            if (f.mChildManager != null) {
                f.mChildManager.moveTo(f.mState);
            }
        } else if (f.mState > newState) {
            if (f.mChildManager != null) {
                f.mChildManager.moveTo(newState);
            }
            if (f.mState >= Fragment.RESUMED && newState < Fragment.RESUMED) {
                f.onPause();
                f.mState = Fragment.STARTED;
            }
            if (f.mState >= Fragment.STARTED && newState < Fragment.STARTED) {
                f.onStop();
                f.mState = Fragment.ACTIVITY_CREATED;
            }
            if (f.mState >= Fragment.ACTIVITY_CREATED && newState < Fragment.ACTIVITY_CREATED) {
                f.onDestroyView();
                if (f.mView != null && f.mContainer != null) {
                    f.mContainer.removeView(f.mView);
                }
                if (!f.mFromLayout) {
                    f.mView = null;
                }
                f.mContainer = null;
                f.mState = Fragment.CREATED;
            }
            if (f.mState >= Fragment.CREATED && newState < Fragment.CREATED) {
                f.onDestroy();
                f.onDetach();
                f.mState = Fragment.INITIALIZING;
                f.mActivity = null;
                f.mParent = null;
                f.mChildManager = null;
            }
        }
    }

    // ---- 바꾸기 묶음이 부르는 것 ----

    void addFragment(Fragment f) {
        if (f.mAdded) {
            throw new IllegalStateException("Fragment already added: " + f);
        }
        if (f.mIndex < 0) {
            f.mIndex = nextIndex++;
            while (active.size() <= f.mIndex) {
                active.add(null);
            }
            active.set(f.mIndex, f);
        }
        f.mFragmentManager = this;
        f.mAdded = true;
        f.mDetached = false;
        added.add(f);
        menuChanged(f);
    }

    void removeFragment(Fragment f) {
        f.mAdded = false;
        added.remove(f);
        menuChanged(f);
    }

    void setHidden(Fragment f, boolean hidden) {
        if (f.mHidden == hidden) {
            return;
        }
        f.mHidden = hidden;
        if (f.mView != null) {
            f.mView.setVisibility(hidden ? View.GONE : View.VISIBLE);
        }
        menuChanged(f);
        f.onHiddenChanged(hidden);
    }

    void setDetached(Fragment f, boolean detached) {
        if (f.mDetached == detached) {
            return;
        }
        f.mDetached = detached;
        if (detached) {
            if (f.mAdded) {
                f.mAdded = false;
                added.remove(f);
            }
        } else if (!f.mAdded) {
            f.mAdded = true;
            added.add(f);
        }
        menuChanged(f);
    }

    private void menuChanged(Fragment f) {
        if (f.mHasMenu && parent == null) {
            activity.invalidateOptionsMenu();
        }
    }

    int nextBackStackIndex() {
        return backStack.size();
    }

    void pushBackStack(BackStackRecord record) {
        backStack.add(record);
        backStackChanged();
    }

    private void backStackChanged() {
        ArrayList<OnBackStackChangedListener> all =
                new ArrayList<OnBackStackChangedListener>(listeners);
        for (int i = 0; i < all.size(); i++) {
            all.get(i).onBackStackChanged();
        }
    }

    /** 바꾸기 묶음을 줄에 세운다. 메인 스레드의 다음 차례에 일어난다. */
    void enqueue(BackStackRecord record) {
        if (destroyed) {
            throw new IllegalStateException("Activity has been destroyed");
        }
        pending.add(record);
        postRun();
    }

    private void postRun() {
        if (posted) {
            return;
        }
        posted = true;
        new Handler().post(new Runnable() {
            public void run() {
                posted = false;
                runPending();
            }
        });
    }

    private boolean runPending() {
        if (executing) {
            return false;
        }
        boolean did = false;
        executing = true;
        try {
            while (!pending.isEmpty()) {
                BackStackRecord next = pending.remove(0);
                if (next == null) {
                    popOne();
                } else {
                    next.run();
                }
                did = true;
            }
        } finally {
            executing = false;
        }
        return did;
    }

    private boolean popOne() {
        if (backStack.isEmpty()) {
            return false;
        }
        BackStackRecord last = backStack.remove(backStack.size() - 1);
        last.undo();
        backStackChanged();
        return true;
    }

    /** 이름이나 번호가 맞는 묶음까지 되돌린다. */
    private boolean popTo(String name, int id, int flags) {
        int at = -1;
        for (int i = backStack.size() - 1; i >= 0; i--) {
            BackStackRecord record = backStack.get(i);
            if ((name != null && name.equals(record.getName())) || (id >= 0 && id == record.index)) {
                at = i;
                break;
            }
        }
        if (at < 0) {
            return false;
        }
        int keep = (flags & POP_BACK_STACK_INCLUSIVE) != 0 ? at : at + 1;
        boolean did = false;
        while (backStack.size() > keep) {
            backStack.remove(backStack.size() - 1).undo();
            did = true;
        }
        if (did) {
            backStackChanged();
        }
        return did;
    }

    // ---- 앱이 부르는 것 ----

    public FragmentTransaction beginTransaction() {
        return new BackStackRecord(this);
    }

    public boolean executePendingTransactions() {
        return runPending();
    }

    public Fragment findFragmentById(int id) {
        for (int i = added.size() - 1; i >= 0; i--) {
            if (added.get(i).mFragmentId == id) {
                return added.get(i);
            }
        }
        for (int i = active.size() - 1; i >= 0; i--) {
            Fragment f = active.get(i);
            if (f != null && f.mFragmentId == id) {
                return f;
            }
        }
        return null;
    }

    public Fragment findFragmentByTag(String tag) {
        if (tag == null) {
            return null;
        }
        for (int i = added.size() - 1; i >= 0; i--) {
            if (tag.equals(added.get(i).mTag)) {
                return added.get(i);
            }
        }
        for (int i = active.size() - 1; i >= 0; i--) {
            Fragment f = active.get(i);
            if (f != null && tag.equals(f.mTag)) {
                return f;
            }
        }
        return null;
    }

    public void popBackStack() {
        // 줄에 null을 세워 두면 차례가 왔을 때 하나 되돌린다.
        pending.add(null);
        postRun();
    }

    public boolean popBackStackImmediate() {
        runPending();
        return popOne();
    }

    public void popBackStack(String name, int flags) {
        popBackStackImmediate(name, flags);
    }

    public boolean popBackStackImmediate(String name, int flags) {
        runPending();
        if (name == null) {
            if ((flags & POP_BACK_STACK_INCLUSIVE) == 0) {
                return popOne();
            }
            boolean did = false;
            while (popOne()) {
                did = true;
            }
            return did;
        }
        return popTo(name, -1, flags);
    }

    public void popBackStack(int id, int flags) {
        popBackStackImmediate(id, flags);
    }

    public boolean popBackStackImmediate(int id, int flags) {
        runPending();
        if (id < 0) {
            throw new IllegalArgumentException("Bad id: " + id);
        }
        return popTo(null, id, flags);
    }

    public int getBackStackEntryCount() {
        return backStack.size();
    }

    public BackStackEntry getBackStackEntryAt(int index) {
        return backStack.get(index);
    }

    public void addOnBackStackChangedListener(OnBackStackChangedListener listener) {
        listeners.add(listener);
    }

    public void removeOnBackStackChangedListener(OnBackStackChangedListener listener) {
        listeners.remove(listener);
    }

    public void putFragment(Bundle bundle, String key, Fragment fragment) {
        if (fragment.mIndex < 0) {
            throw new IllegalStateException("Fragment " + fragment
                    + " is not currently in the FragmentManager");
        }
        bundle.putInt(key, fragment.mIndex);
    }

    public Fragment getFragment(Bundle bundle, String key) {
        int index = bundle.getInt(key, -1);
        if (index < 0 || index >= active.size()) {
            return null;
        }
        return active.get(index);
    }

    public boolean isDestroyed() {
        return destroyed;
    }
}
