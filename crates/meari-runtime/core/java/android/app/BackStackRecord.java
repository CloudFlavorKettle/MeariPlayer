/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.view.View;
import java.util.ArrayList;

/** 조각 바꾸기 한 묶음의 실제 내용. 쌓아 두었다가 거꾸로 되돌릴 수 있다. */
final class BackStackRecord extends FragmentTransaction implements FragmentManager.BackStackEntry {
    private static final int OP_ADD = 1;
    private static final int OP_REPLACE = 2;
    private static final int OP_REMOVE = 3;
    private static final int OP_HIDE = 4;
    private static final int OP_SHOW = 5;
    private static final int OP_DETACH = 6;
    private static final int OP_ATTACH = 7;

    private static final class Op {
        int cmd;
        Fragment fragment;
        /** 바꿔 넣기(replace)가 밀어낸 조각들. */
        ArrayList<Fragment> removed;
    }

    private final FragmentManagerImpl manager;
    private final ArrayList<Op> ops = new ArrayList<Op>();
    private boolean addToBackStack;
    private boolean allowAddToBackStack = true;
    private String name;
    private boolean committed;
    int index = -1;

    BackStackRecord(FragmentManagerImpl manager) {
        this.manager = manager;
    }

    public int getId() {
        return index;
    }

    public String getName() {
        return name;
    }

    private FragmentTransaction op(int cmd, Fragment fragment) {
        if (fragment == null) {
            throw new NullPointerException("fragment == null");
        }
        Op op = new Op();
        op.cmd = cmd;
        op.fragment = fragment;
        ops.add(op);
        return this;
    }

    private FragmentTransaction place(int containerViewId, Fragment fragment, String tag,
            int cmd) {
        if (tag != null) {
            if (fragment.mTag != null && !tag.equals(fragment.mTag)) {
                throw new IllegalStateException("Can't change tag of fragment " + fragment
                        + ": was " + fragment.mTag + " now " + tag);
            }
            fragment.mTag = tag;
        }
        if (containerViewId != 0) {
            if (fragment.mFragmentId != 0 && fragment.mFragmentId != containerViewId) {
                throw new IllegalStateException("Can't change container ID of fragment "
                        + fragment + ": was " + fragment.mFragmentId + " now "
                        + containerViewId);
            }
            fragment.mContainerId = containerViewId;
            fragment.mFragmentId = containerViewId;
        }
        return op(cmd, fragment);
    }

    public FragmentTransaction add(Fragment fragment, String tag) {
        return place(0, fragment, tag, OP_ADD);
    }

    public FragmentTransaction add(int containerViewId, Fragment fragment) {
        return place(containerViewId, fragment, null, OP_ADD);
    }

    public FragmentTransaction add(int containerViewId, Fragment fragment, String tag) {
        return place(containerViewId, fragment, tag, OP_ADD);
    }

    public FragmentTransaction replace(int containerViewId, Fragment fragment) {
        return replace(containerViewId, fragment, null);
    }

    public FragmentTransaction replace(int containerViewId, Fragment fragment, String tag) {
        if (containerViewId == 0) {
            throw new IllegalArgumentException("Must use non-zero containerViewId");
        }
        return place(containerViewId, fragment, tag, OP_REPLACE);
    }

    public FragmentTransaction remove(Fragment fragment) {
        return op(OP_REMOVE, fragment);
    }

    public FragmentTransaction hide(Fragment fragment) {
        return op(OP_HIDE, fragment);
    }

    public FragmentTransaction show(Fragment fragment) {
        return op(OP_SHOW, fragment);
    }

    public FragmentTransaction detach(Fragment fragment) {
        return op(OP_DETACH, fragment);
    }

    public FragmentTransaction attach(Fragment fragment) {
        return op(OP_ATTACH, fragment);
    }

    public boolean isEmpty() {
        return ops.isEmpty();
    }

    // 넘어가는 움직임은 메아리에 없다: 받기만 한다.
    public FragmentTransaction setCustomAnimations(int enter, int exit) {
        return this;
    }

    public FragmentTransaction setCustomAnimations(int enter, int exit, int popEnter,
            int popExit) {
        return this;
    }

    public FragmentTransaction setTransition(int transit) {
        return this;
    }

    public FragmentTransaction setTransitionStyle(int styleRes) {
        return this;
    }

    public FragmentTransaction addSharedElement(View sharedElement, String name) {
        return this;
    }

    public FragmentTransaction setBreadCrumbTitle(CharSequence text) {
        return this;
    }

    public FragmentTransaction setBreadCrumbShortTitle(CharSequence text) {
        return this;
    }

    public FragmentTransaction addToBackStack(String name) {
        if (!allowAddToBackStack) {
            throw new IllegalStateException(
                    "This FragmentTransaction is not allowed to be added to the back stack.");
        }
        addToBackStack = true;
        this.name = name;
        return this;
    }

    public boolean isAddToBackStackAllowed() {
        return allowAddToBackStack;
    }

    public FragmentTransaction disallowAddToBackStack() {
        if (addToBackStack) {
            throw new IllegalStateException(
                    "This transaction is already being added to the back stack");
        }
        allowAddToBackStack = false;
        return this;
    }

    private void markCommitted() {
        if (committed) {
            throw new IllegalStateException("commit already called");
        }
        committed = true;
    }

    public int commit() {
        markCommitted();
        if (addToBackStack) {
            index = manager.nextBackStackIndex();
        }
        manager.enqueue(this);
        return index;
    }

    public int commitAllowingStateLoss() {
        return commit();
    }

    public void commitNow() {
        disallowAddToBackStack();
        markCommitted();
        manager.executePendingTransactions();
        run();
    }

    public void commitNowAllowingStateLoss() {
        commitNow();
    }

    /** 적힌 일들을 차례로 한다. */
    void run() {
        for (int i = 0; i < ops.size(); i++) {
            Op op = ops.get(i);
            Fragment f = op.fragment;
            switch (op.cmd) {
                case OP_ADD:
                    manager.addFragment(f);
                    break;
                case OP_REPLACE: {
                    ArrayList<Fragment> now = new ArrayList<Fragment>(manager.added);
                    for (int j = now.size() - 1; j >= 0; j--) {
                        Fragment old = now.get(j);
                        if (old.mContainerId == f.mContainerId && old != f) {
                            if (op.removed == null) {
                                op.removed = new ArrayList<Fragment>();
                            }
                            op.removed.add(old);
                            if (addToBackStack) {
                                old.mBackStackNesting++;
                            }
                            manager.removeFragment(old);
                        }
                    }
                    if (!f.mAdded) {
                        manager.addFragment(f);
                    }
                    break;
                }
                case OP_REMOVE:
                    if (addToBackStack) {
                        f.mBackStackNesting++;
                    }
                    manager.removeFragment(f);
                    break;
                case OP_HIDE:
                    manager.setHidden(f, true);
                    break;
                case OP_SHOW:
                    manager.setHidden(f, false);
                    break;
                case OP_DETACH:
                    manager.setDetached(f, true);
                    break;
                default:
                    manager.setDetached(f, false);
                    break;
            }
        }
        manager.moveAll();
        if (addToBackStack) {
            manager.pushBackStack(this);
        }
    }

    /** 했던 일들을 거꾸로 되돌린다. */
    void undo() {
        for (int i = ops.size() - 1; i >= 0; i--) {
            Op op = ops.get(i);
            Fragment f = op.fragment;
            switch (op.cmd) {
                case OP_ADD:
                    manager.removeFragment(f);
                    break;
                case OP_REPLACE:
                    manager.removeFragment(f);
                    if (op.removed != null) {
                        for (int j = op.removed.size() - 1; j >= 0; j--) {
                            Fragment old = op.removed.get(j);
                            old.mBackStackNesting--;
                            manager.addFragment(old);
                        }
                        op.removed = null;
                    }
                    break;
                case OP_REMOVE:
                    f.mBackStackNesting--;
                    manager.addFragment(f);
                    break;
                case OP_HIDE:
                    manager.setHidden(f, false);
                    break;
                case OP_SHOW:
                    manager.setHidden(f, true);
                    break;
                case OP_DETACH:
                    manager.setDetached(f, false);
                    break;
                default:
                    manager.setDetached(f, true);
                    break;
            }
        }
        manager.moveAll();
    }
}
