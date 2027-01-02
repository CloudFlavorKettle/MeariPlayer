/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.DialogInterface;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import dev.meari.android.Host;

/** 알리거나 묻는 대화 상자: 제목, 글, 고를 것들의 목록, 단추 셋까지. */
public class AlertDialog extends Dialog {
    private CharSequence message;
    private View view;
    private android.widget.ListAdapter adapter;
    private CharSequence[] items;
    private boolean singleChoice;
    private int checkedItem = -1;
    private DialogInterface.OnClickListener itemListener;
    // 차례: 긍정(BUTTON_POSITIVE), 부정, 중립.
    private final CharSequence[] buttonText = new CharSequence[3];
    private final DialogInterface.OnClickListener[] buttonListener =
            new DialogInterface.OnClickListener[3];
    private final Button[] buttons = new Button[3];

    protected AlertDialog(Context context) {
        super(context);
    }

    protected AlertDialog(Context context, int themeResId) {
        super(context);
    }

    public void setMessage(CharSequence message) {
        this.message = message;
        refresh();
    }

    public void setView(View view, int viewSpacingLeft, int viewSpacingTop,
            int viewSpacingRight, int viewSpacingBottom) {
        setView(view);
    }

    public void setView(View view) {
        detach();
        this.view = view;
        refresh();
    }

    public void setButton(int whichButton, CharSequence text,
            DialogInterface.OnClickListener listener) {
        int index = -1 - whichButton;
        if (index >= 0 && index < 3) {
            buttonText[index] = text;
            buttonListener[index] = listener;
            refresh();
        }
    }

    /** 떠 있는 대화 상자의 단추. 그 단추가 없거나 아직 띄우지 않았으면 null. */
    public Button getButton(int whichButton) {
        int index = -1 - whichButton;
        return index >= 0 && index < 3 ? buttons[index] : null;
    }

    @Override
    void fill(LinearLayout panel) {
        super.fill(panel);
        final Context context = getContext();
        if (message != null) {
            TextView text = new TextView(context);
            text.setText(message);
            text.setPadding(4, 4, 4, 12);
            // 긴 글은 밀어 가며 읽는다: 자리가 모자라면 글 쪽이 줄어든다.
            ScrollView scroll = new ScrollView(context);
            scroll.addView(text);
            panel.addView(scroll, new LinearLayout.LayoutParams(-1, -2, 1f));
        }
        if (view != null) {
            panel.addView(view);
        }
        if (adapter != null) {
            // 앱이 준 어댑터의 줄들: 한꺼번에 모두 만들어 쌓는다.
            LinearLayout list = new LinearLayout(context);
            list.setOrientation(LinearLayout.VERTICAL);
            for (int i = 0; i < adapter.getCount(); i++) {
                final int which = i;
                View row = adapter.getView(i, null, list);
                row.setOnClickListener(new View.OnClickListener() {
                    @Override
                    public void onClick(View v) {
                        pickItem(which);
                    }
                });
                list.addView(row);
            }
            ScrollView scroll = new ScrollView(context);
            scroll.addView(list);
            panel.addView(scroll, new LinearLayout.LayoutParams(-1, -2, 1f));
        }
        if (items != null) {
            LinearLayout list = new LinearLayout(context);
            list.setOrientation(LinearLayout.VERTICAL);
            for (int i = 0; i < items.length; i++) {
                final int which = i;
                TextView row = new TextView(context);
                String mark = !singleChoice ? "" : (i == checkedItem ? "(●) " : "(  ) ");
                row.setText(mark + items[i]);
                row.setPadding(4, 12, 4, 12);
                if (singleChoice && i == checkedItem) {
                    row.setTextColor(Host.accentColor());
                }
                row.setOnClickListener(new View.OnClickListener() {
                    @Override
                    public void onClick(View v) {
                        pickItem(which);
                    }
                });
                list.addView(row);
            }
            ScrollView scroll = new ScrollView(context);
            scroll.addView(list);
            panel.addView(scroll, new LinearLayout.LayoutParams(-1, -2, 1f));
        }
        LinearLayout row = new LinearLayout(context);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.RIGHT);
        boolean any = false;
        // 폰에서처럼 부정, 중립, 긍정의 차례로 놓는다.
        int[] order = {1, 2, 0};
        for (int k = 0; k < order.length; k++) {
            final int index = order[k];
            buttons[index] = null;
            if (buttonText[index] == null) {
                continue;
            }
            Button button = new Button(context);
            button.setText(buttonText[index]);
            button.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    pressButton(index);
                }
            });
            buttons[index] = button;
            row.addView(button);
            any = true;
        }
        if (any) {
            panel.addView(row);
        }
    }

    private void pressButton(int index) {
        DialogInterface.OnClickListener listener = buttonListener[index];
        if (listener != null) {
            listener.onClick(this, -1 - index);
        }
        dismiss();
    }

    private void pickItem(int which) {
        if (singleChoice) {
            // 하나만 고르는 목록은 골라도 닫히지 않는다 (닫는 것은 앱의 몫이다).
            checkedItem = which;
            if (itemListener != null) {
                itemListener.onClick(this, which);
            }
            refresh();
        } else {
            if (itemListener != null) {
                itemListener.onClick(this, which);
            }
            dismiss();
        }
    }

    /** 대화 상자를 조금씩 정해 가며 만드는 도우미. */
    public static class Builder {
        private final Context context;
        private CharSequence title;
        private CharSequence message;
        private View view;
    private android.widget.ListAdapter adapter;
        private CharSequence[] items;
        private boolean singleChoice;
        private int checkedItem = -1;
        private DialogInterface.OnClickListener itemListener;
        private final CharSequence[] buttonText = new CharSequence[3];
        private final DialogInterface.OnClickListener[] buttonListener =
                new DialogInterface.OnClickListener[3];
        private boolean cancelable = true;
        private DialogInterface.OnCancelListener onCancel;
        private DialogInterface.OnDismissListener onDismiss;

        public Builder(Context context) {
            this.context = context;
        }

        public Builder(Context context, int themeResId) {
            this.context = context;
        }

        public Context getContext() {
            return context;
        }

        public Builder setTitle(CharSequence title) {
            this.title = title;
            return this;
        }

        public Builder setTitle(int titleId) {
            return setTitle(context.getString(titleId));
        }

        public Builder setMessage(CharSequence message) {
            this.message = message;
            return this;
        }

        public Builder setMessage(int messageId) {
            return setMessage(context.getString(messageId));
        }

        public Builder setIcon(int iconId) {
            return this;
        }

        public Builder setView(View view) {
            this.view = view;
            return this;
        }

        public Builder setView(int layoutResId) {
            this.view = android.view.LayoutInflater.from(context).inflate(layoutResId, null);
            return this;
        }

        public Builder setAdapter(android.widget.ListAdapter adapter,
                DialogInterface.OnClickListener listener) {
            this.adapter = adapter;
            this.itemListener = listener;
            this.singleChoice = false;
            return this;
        }

        private Builder button(int index, CharSequence text,
                DialogInterface.OnClickListener listener) {
            buttonText[index] = text;
            buttonListener[index] = listener;
            return this;
        }

        public Builder setPositiveButton(CharSequence text,
                DialogInterface.OnClickListener listener) {
            return button(0, text, listener);
        }

        public Builder setPositiveButton(int textId, DialogInterface.OnClickListener listener) {
            return button(0, context.getString(textId), listener);
        }

        public Builder setNegativeButton(CharSequence text,
                DialogInterface.OnClickListener listener) {
            return button(1, text, listener);
        }

        public Builder setNegativeButton(int textId, DialogInterface.OnClickListener listener) {
            return button(1, context.getString(textId), listener);
        }

        public Builder setNeutralButton(CharSequence text,
                DialogInterface.OnClickListener listener) {
            return button(2, text, listener);
        }

        public Builder setNeutralButton(int textId, DialogInterface.OnClickListener listener) {
            return button(2, context.getString(textId), listener);
        }

        public Builder setCancelable(boolean cancelable) {
            this.cancelable = cancelable;
            return this;
        }

        public Builder setOnCancelListener(DialogInterface.OnCancelListener listener) {
            onCancel = listener;
            return this;
        }

        public Builder setOnDismissListener(DialogInterface.OnDismissListener listener) {
            onDismiss = listener;
            return this;
        }

        public Builder setItems(CharSequence[] items, DialogInterface.OnClickListener listener) {
            this.items = items;
            this.itemListener = listener;
            this.singleChoice = false;
            return this;
        }

        public Builder setItems(int itemsId, DialogInterface.OnClickListener listener) {
            return setItems(context.getResources().getStringArray(itemsId), listener);
        }

        public Builder setSingleChoiceItems(CharSequence[] items, int checkedItem,
                DialogInterface.OnClickListener listener) {
            this.items = items;
            this.itemListener = listener;
            this.checkedItem = checkedItem;
            this.singleChoice = true;
            return this;
        }

        public Builder setSingleChoiceItems(int itemsId, int checkedItem,
                DialogInterface.OnClickListener listener) {
            return setSingleChoiceItems(
                    context.getResources().getStringArray(itemsId), checkedItem, listener);
        }

        public AlertDialog create() {
            AlertDialog dialog = new AlertDialog(context);
            if (title != null) {
                dialog.setTitle(title);
            }
            dialog.message = message;
            dialog.view = view;
            dialog.adapter = adapter;
            dialog.items = items;
            dialog.singleChoice = singleChoice;
            dialog.checkedItem = checkedItem;
            dialog.itemListener = itemListener;
            for (int i = 0; i < 3; i++) {
                dialog.buttonText[i] = buttonText[i];
                dialog.buttonListener[i] = buttonListener[i];
            }
            dialog.setCancelable(cancelable);
            dialog.setOnCancelListener(onCancel);
            dialog.setOnDismissListener(onDismiss);
            return dialog;
        }

        public AlertDialog show() {
            AlertDialog dialog = create();
            dialog.show();
            return dialog;
        }
    }
}
