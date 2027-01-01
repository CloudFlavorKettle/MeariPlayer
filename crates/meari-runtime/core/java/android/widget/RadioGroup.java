/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import android.view.View;
import android.view.ViewGroup;

/** 라디오 버튼들을 담아 그 가운데 하나만 켜지게 하는 묶음. */
public class RadioGroup extends LinearLayout {
    public interface OnCheckedChangeListener {
        void onCheckedChanged(RadioGroup group, int checkedId);
    }

    private int checkedId = -1;
    private boolean settling;
    private OnCheckedChangeListener listener;
    private final CompoundButton.OnCheckedChangeListener child =
            new CompoundButton.OnCheckedChangeListener() {
                public void onCheckedChanged(CompoundButton button, boolean isChecked) {
                    if (settling) {
                        return;
                    }
                    if (isChecked) {
                        select(button.getId(), button);
                    } else if (button.getId() == checkedId) {
                        select(-1, null);
                    }
                }
            };

    public RadioGroup(Context context) {
        super(context);
        setOrientation(VERTICAL);
    }

    public RadioGroup(Context context, AttributeSet attrs) {
        super(context, attrs);
        if (dev.meari.android.Host.attr(attrs, "orientation") == null) {
            setOrientation(VERTICAL);
        }
    }

    private void adopt(View view) {
        if (view instanceof RadioButton) {
            RadioButton button = (RadioButton) view;
            button.groupListener = child;
            if (button.isChecked()) {
                select(button.getId(), button);
            }
        }
    }

    @Override
    public void addView(View view) {
        super.addView(view);
        adopt(view);
    }

    @Override
    public void addView(View view, ViewGroup.LayoutParams params) {
        super.addView(view, params);
        adopt(view);
    }

    @Override
    public void addView(View view, int index) {
        super.addView(view, index);
        adopt(view);
    }

    @Override
    public void addView(View view, int index, ViewGroup.LayoutParams params) {
        super.addView(view, index, params);
        adopt(view);
    }

    /** 화면 XML로 넣은 자식들은 addView를 거치지 않는다. 다 읽은 뒤에 맡는다. */
    @Override
    protected void onFinishInflate() {
        for (int i = 0; i < getChildCount(); i++) {
            adopt(getChildAt(i));
        }
    }

    private void select(int id, CompoundButton chosen) {
        settling = true;
        for (int i = 0; i < getChildCount(); i++) {
            View view = getChildAt(i);
            if (view instanceof RadioButton && view != chosen) {
                ((RadioButton) view).setChecked(false);
            }
        }
        settling = false;
        if (checkedId != id) {
            checkedId = id;
            if (listener != null) {
                listener.onCheckedChanged(this, id);
            }
        }
    }

    public void check(int id) {
        if (id == -1) {
            clearCheck();
            return;
        }
        View view = findViewById(id);
        if (view instanceof RadioButton) {
            ((RadioButton) view).setChecked(true);
        }
    }

    public void clearCheck() {
        select(-1, null);
    }

    public int getCheckedRadioButtonId() {
        return checkedId;
    }

    public void setOnCheckedChangeListener(OnCheckedChangeListener listener) {
        this.listener = listener;
    }
}
