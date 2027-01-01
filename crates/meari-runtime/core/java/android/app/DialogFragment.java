/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.DialogInterface;
import android.os.Bundle;
import android.view.View;

/** 대화 상자로 뜨는 조각. */
public class DialogFragment extends Fragment
        implements DialogInterface.OnCancelListener, DialogInterface.OnDismissListener {
    public static final int STYLE_NORMAL = 0;
    public static final int STYLE_NO_TITLE = 1;
    public static final int STYLE_NO_FRAME = 2;
    public static final int STYLE_NO_INPUT = 3;

    private Dialog dialog;
    private boolean cancelable = true;
    private boolean showsDialog = true;
    private boolean dismissed;
    private int theme;

    public DialogFragment() {
    }

    public void setStyle(int style, int theme) {
        this.theme = theme;
    }

    public int getTheme() {
        return theme;
    }

    public void show(FragmentManager manager, String tag) {
        dismissed = false;
        FragmentTransaction ft = manager.beginTransaction();
        ft.add(this, tag);
        ft.commit();
    }

    public int show(FragmentTransaction transaction, String tag) {
        dismissed = false;
        transaction.add(this, tag);
        return transaction.commit();
    }

    public void dismiss() {
        dismissInternal();
    }

    public void dismissAllowingStateLoss() {
        dismissInternal();
    }

    private void dismissInternal() {
        if (dismissed) {
            return;
        }
        dismissed = true;
        if (dialog != null) {
            dialog.dismiss();
        }
        if (mFragmentManager != null) {
            FragmentTransaction ft = mFragmentManager.beginTransaction();
            ft.remove(this);
            ft.commit();
        }
    }

    public Dialog getDialog() {
        return dialog;
    }

    public void setCancelable(boolean cancelable) {
        this.cancelable = cancelable;
        if (dialog != null) {
            dialog.setCancelable(cancelable);
        }
    }

    public boolean isCancelable() {
        return cancelable;
    }

    public void setShowsDialog(boolean showsDialog) {
        this.showsDialog = showsDialog;
    }

    public boolean getShowsDialog() {
        return showsDialog;
    }

    /** 앱이 재정의해 자기 대화 상자(AlertDialog 등)를 만든다. */
    public Dialog onCreateDialog(Bundle savedInstanceState) {
        return new Dialog(getActivity(), theme);
    }

    public void onCancel(DialogInterface dialog) {
    }

    public void onDismiss(DialogInterface dialog) {
        // 사용자가 닫았으면(바깥 누르기, 단추) 조각도 뺀다.
        if (!dismissed) {
            dismissInternal();
        }
    }

    @Override
    void beforeCreateView() {
        // 자리(container)에 끼워 넣은 것이면 보통 조각처럼 뷰만 쓴다.
        if (!showsDialog || mContainerId != 0) {
            return;
        }
        dialog = onCreateDialog(null);
        if (dialog != null) {
            dialog.setCancelable(cancelable);
            dialog.setOnCancelListener(this);
            dialog.setOnDismissListener(this);
        }
    }

    @Override
    public void onActivityCreated(Bundle savedInstanceState) {
        super.onActivityCreated(savedInstanceState);
        if (dialog == null) {
            return;
        }
        View view = getView();
        if (view != null) {
            dialog.setContentView(view);
        }
        Activity activity = getActivity();
        if (activity != null) {
            dialog.setOwnerActivity(activity);
        }
    }

    @Override
    public void onStart() {
        super.onStart();
        if (dialog != null && !dismissed) {
            dialog.show();
        }
    }

    @Override
    public void onStop() {
        super.onStop();
        if (dialog != null) {
            dialog.hide();
        }
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        if (dialog != null) {
            // 조각이 없어져서 닫는 것이다: onDismiss가 조각을 다시 빼지 않게 한다.
            dismissed = true;
            dialog.dismiss();
            dialog = null;
        }
    }
}
