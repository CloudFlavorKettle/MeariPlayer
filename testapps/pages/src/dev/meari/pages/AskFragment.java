package dev.meari.pages;

import android.app.AlertDialog;
import android.app.Dialog;
import android.app.DialogFragment;
import android.content.DialogInterface;
import android.os.Bundle;

/** 대화 상자로 뜨는 조각. */
public class AskFragment extends DialogFragment {
    @Override
    public Dialog onCreateDialog(Bundle saved) {
        return new AlertDialog.Builder(getActivity())
                .setMessage("계속할까요?")
                .setPositiveButton("예", new DialogInterface.OnClickListener() {
                    public void onClick(DialogInterface dialog, int which) {
                        ((PagesActivity) getActivity()).say("예");
                    }
                })
                .setNegativeButton("아니오", null)
                .create();
    }

    @Override
    public void onDismiss(DialogInterface dialog) {
        super.onDismiss(dialog);
        if (getActivity() != null) {
            ((PagesActivity) getActivity()).say("닫힘");
        }
    }
}
