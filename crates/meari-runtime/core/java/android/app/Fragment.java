/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.Intent;
import android.content.res.Resources;
import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.Menu;
import android.view.MenuInflater;
import android.view.MenuItem;
import android.view.View;
import android.view.ViewGroup;
import dev.meari.android.Host;

/**
 * 화면 조각: 화면(Activity) 안에 끼워 넣는, 자기 뷰와 생명주기를 가진 부분.
 * 조각을 넣고 빼고 상태를 옮기는 일은 FragmentManagerImpl이 한다.
 */
public class Fragment {
    // 조각의 상태. 런타임(screens.rs)이 화면의 상태를 알려 줄 때 쓰는 번호와 같다.
    static final int INITIALIZING = 0;
    static final int CREATED = 1;
    static final int ACTIVITY_CREATED = 2;
    static final int STARTED = 3;
    static final int RESUMED = 4;

    /** 조각을 이름으로 만들지 못했다. */
    public static class InstantiationException extends RuntimeException {
        public InstantiationException(String msg, Exception cause) {
            super(msg, cause);
        }
    }

    int mState = INITIALIZING;
    Activity mActivity;
    FragmentManagerImpl mFragmentManager;
    FragmentManagerImpl mChildManager;
    Fragment mParent;
    String mTag;
    int mFragmentId;
    int mContainerId;
    int mIndex = -1;
    View mView;
    ViewGroup mContainer;
    Bundle mArguments;
    boolean mAdded;
    boolean mHidden;
    boolean mDetached;
    boolean mFromLayout;
    boolean mHasMenu;
    boolean mMenuVisible = true;
    boolean mRetainInstance;
    int mBackStackNesting;
    Fragment mTarget;
    int mTargetRequestCode;

    public Fragment() {
    }

    public static Fragment instantiate(Context context, String fname) {
        return instantiate(context, fname, null);
    }

    public static Fragment instantiate(Context context, String fname, Bundle args) {
        Object made = Host.newInstance(fname);
        if (!(made instanceof Fragment)) {
            throw new InstantiationException("Unable to instantiate fragment " + fname
                    + ": make sure class is a valid subclass of Fragment", null);
        }
        Fragment fragment = (Fragment) made;
        if (args != null) {
            fragment.mArguments = args;
        }
        return fragment;
    }

    // ---- 묻기 ----

    public final int getId() {
        return mFragmentId;
    }

    public final String getTag() {
        return mTag;
    }

    public void setArguments(Bundle args) {
        if (mIndex >= 0) {
            throw new IllegalStateException("Fragment already active");
        }
        mArguments = args;
    }

    public final Bundle getArguments() {
        return mArguments;
    }

    public void setTargetFragment(Fragment fragment, int requestCode) {
        mTarget = fragment;
        mTargetRequestCode = requestCode;
    }

    public final Fragment getTargetFragment() {
        return mTarget;
    }

    public final int getTargetRequestCode() {
        return mTargetRequestCode;
    }

    public Context getContext() {
        return mActivity;
    }

    public final Activity getActivity() {
        return mActivity;
    }

    public final Object getHost() {
        return mActivity;
    }

    public final Resources getResources() {
        return attached().getResources();
    }

    public final CharSequence getText(int resId) {
        return getResources().getText(resId);
    }

    public final String getString(int resId) {
        return getResources().getString(resId);
    }

    public final String getString(int resId, Object... formatArgs) {
        return getResources().getString(resId, formatArgs);
    }

    private Activity attached() {
        if (mActivity == null) {
            throw new IllegalStateException("Fragment " + this + " not attached to Activity");
        }
        return mActivity;
    }

    public final FragmentManager getFragmentManager() {
        return mFragmentManager;
    }

    /** 이 조각 안에 다시 조각을 넣을 때 쓰는 관리자. */
    public LoaderManager getLoaderManager() {
        return LoaderManager.of(this);
    }

    public final FragmentManager getChildFragmentManager() {
        if (mChildManager == null) {
            mChildManager = new FragmentManagerImpl(attached(), this);
            mChildManager.moveTo(mState);
        }
        return mChildManager;
    }

    public final Fragment getParentFragment() {
        return mParent;
    }

    public final boolean isAdded() {
        return mActivity != null && mAdded;
    }

    public final boolean isDetached() {
        return mDetached;
    }

    public final boolean isRemoving() {
        return !mAdded && mState > INITIALIZING;
    }

    public final boolean isInLayout() {
        return mFromLayout;
    }

    public final boolean isResumed() {
        return mState >= RESUMED;
    }

    public final boolean isVisible() {
        return isAdded() && !mHidden && mView != null && mView.getVisibility() == View.VISIBLE;
    }

    public final boolean isHidden() {
        return mHidden;
    }

    public void onHiddenChanged(boolean hidden) {
    }

    public void setRetainInstance(boolean retain) {
        mRetainInstance = retain;
    }

    public final boolean getRetainInstance() {
        return mRetainInstance;
    }

    public void setHasOptionsMenu(boolean hasMenu) {
        if (mHasMenu != hasMenu) {
            mHasMenu = hasMenu;
            if (isAdded() && !mHidden) {
                mActivity.invalidateOptionsMenu();
            }
        }
    }

    public void setMenuVisibility(boolean menuVisible) {
        if (mMenuVisible != menuVisible) {
            mMenuVisible = menuVisible;
            if (mHasMenu && isAdded() && !mHidden) {
                mActivity.invalidateOptionsMenu();
            }
        }
    }

    public void setUserVisibleHint(boolean isVisibleToUser) {
    }

    public boolean getUserVisibleHint() {
        return true;
    }

    public View getView() {
        return mView;
    }

    public final LayoutInflater getLayoutInflater() {
        return LayoutInflater.from(attached());
    }

    // ---- 다른 화면 열기 ----

    public void startActivity(Intent intent) {
        attached().startActivity(intent);
    }

    public void startActivity(Intent intent, Bundle options) {
        attached().startActivity(intent);
    }

    /** 결과는 이 조각의 onActivityResult로 돌아온다 (요청 번호의 윗자리에 조각의 번호를 싣는다). */
    public void startActivityForResult(Intent intent, int requestCode) {
        if (requestCode < 0) {
            attached().startActivity(intent);
            return;
        }
        if ((requestCode & 0xffff0000) != 0) {
            throw new IllegalArgumentException("Can only use lower 16 bits for requestCode");
        }
        attached().startActivityForResult(intent, ((mIndex + 1) << 16) + requestCode);
    }

    public void startActivityForResult(Intent intent, int requestCode, Bundle options) {
        startActivityForResult(intent, requestCode);
    }

    public void onActivityResult(int requestCode, int resultCode, Intent data) {
    }

    // ---- 생명주기: 앱이 재정의한다 ----

    public void onAttach(Context context) {
        if (context instanceof Activity) {
            onAttach((Activity) context);
        }
    }

    public void onAttach(Activity activity) {
    }

    public void onCreate(Bundle savedInstanceState) {
    }

    public View onCreateView(LayoutInflater inflater, ViewGroup container,
            Bundle savedInstanceState) {
        return null;
    }

    public void onViewCreated(View view, Bundle savedInstanceState) {
    }

    public void onActivityCreated(Bundle savedInstanceState) {
    }

    public void onViewStateRestored(Bundle savedInstanceState) {
    }

    public void onStart() {
    }

    public void onResume() {
    }

    public void onSaveInstanceState(Bundle outState) {
    }

    public void onPause() {
    }

    public void onStop() {
    }

    public void onDestroyView() {
    }

    public void onDestroy() {
    }

    public void onDetach() {
    }

    public void onLowMemory() {
    }

    public void onCreateOptionsMenu(Menu menu, MenuInflater inflater) {
    }

    public void onPrepareOptionsMenu(Menu menu) {
    }

    public void onDestroyOptionsMenu() {
    }

    public boolean onOptionsItemSelected(MenuItem item) {
        return false;
    }

    /** 뷰를 만들기 직전에 불린다. DialogFragment가 대화 상자를 만드는 데 쓴다. */
    void beforeCreateView() {
    }

    @Override
    public final boolean equals(Object o) {
        return super.equals(o);
    }

    @Override
    public final int hashCode() {
        return super.hashCode();
    }

    @Override
    public String toString() {
        StringBuilder out = new StringBuilder(getClass().getName());
        out.append('{').append(mIndex);
        if (mFragmentId != 0) {
            out.append(" id=0x").append(Integer.toHexString(mFragmentId));
        }
        if (mTag != null) {
            out.append(' ').append(mTag);
        }
        return out.append('}').toString();
    }
}
