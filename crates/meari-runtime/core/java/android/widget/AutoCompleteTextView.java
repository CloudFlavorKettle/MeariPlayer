/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.drawable.Drawable;
import android.util.AttributeSet;

/**
 * 치는 동안 맞는 것들을 아래에 펼쳐 보여 주는 입력창. 메아리에는 펼쳐지는 목록이 없다: 보통
 * 입력창으로 쓰이고, 어댑터와 설정은 기억만 한다.
 */
public class AutoCompleteTextView extends EditText {
    public interface Validator {
        boolean isValid(CharSequence text);

        CharSequence fixText(CharSequence invalidText);
    }

    public interface OnDismissListener {
        void onDismiss();
    }

    private ListAdapter adapter;
    private int threshold = 2;
    private Validator validator;
    private AdapterView.OnItemClickListener itemClick;
    private AdapterView.OnItemSelectedListener itemSelected;
    private CharSequence hint;
    private boolean noticed;

    public AutoCompleteTextView(Context context) {
        super(context);
    }

    public AutoCompleteTextView(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public AutoCompleteTextView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
    }

    public AutoCompleteTextView(Context context, AttributeSet attrs, int defStyleAttr,
            int defStyleRes) {
        super(context, attrs, defStyleAttr);
    }

    public <T extends ListAdapter & Filterable> void setAdapter(T adapter) {
        this.adapter = adapter;
    }

    public ListAdapter getAdapter() {
        return adapter;
    }

    public int getThreshold() {
        return threshold;
    }

    public void setThreshold(int threshold) {
        this.threshold = threshold <= 0 ? 1 : threshold;
    }

    public void setCompletionHint(CharSequence hint) {
        this.hint = hint;
    }

    public CharSequence getCompletionHint() {
        return hint;
    }

    public void setOnItemClickListener(AdapterView.OnItemClickListener l) {
        itemClick = l;
    }

    public void setOnItemSelectedListener(AdapterView.OnItemSelectedListener l) {
        itemSelected = l;
    }

    public AdapterView.OnItemClickListener getOnItemClickListener() {
        return itemClick;
    }

    public AdapterView.OnItemSelectedListener getOnItemSelectedListener() {
        return itemSelected;
    }

    public void setOnDismissListener(OnDismissListener dismissListener) {
    }

    public void setValidator(Validator validator) {
        this.validator = validator;
    }

    public Validator getValidator() {
        return validator;
    }

    public void performValidation() {
        if (validator != null && !validator.isValid(getText())) {
            setText(validator.fixText(getText()));
        }
    }

    /** 거르지 않고 글만 바꾼다 (메아리에서는 보통 setText와 같다). */
    public void setText(CharSequence text, boolean filter) {
        setText(text);
    }

    public boolean enoughToFilter() {
        return getText().length() >= threshold;
    }

    public void showDropDown() {
        if (!noticed) {
            noticed = true;
            dev.meari.android.Host.notice("AutoCompleteTextView.showDropDown (펼쳐지는 목록 없음)");
        }
    }

    public void dismissDropDown() {
    }

    public boolean isPopupShowing() {
        return false;
    }

    public boolean isPerformingCompletion() {
        return false;
    }

    public void performCompletion() {
    }

    public void clearListSelection() {
    }

    public void setListSelection(int position) {
    }

    public int getListSelection() {
        return -1;
    }

    protected void performFiltering(CharSequence text, int keyCode) {
    }

    protected void replaceText(CharSequence text) {
        setText(text);
    }

    protected CharSequence convertSelectionToString(Object selectedItem) {
        return selectedItem == null ? "" : selectedItem.toString();
    }

    public void setDropDownBackgroundDrawable(Drawable d) {
    }

    public void setDropDownBackgroundResource(int id) {
    }

    public Drawable getDropDownBackground() {
        return null;
    }

    public void setDropDownWidth(int width) {
    }

    public int getDropDownWidth() {
        return -2;
    }

    public void setDropDownHeight(int height) {
    }

    public int getDropDownHeight() {
        return -2;
    }

    public void setDropDownAnchor(int id) {
    }

    public int getDropDownAnchor() {
        return -1;
    }

    public void setDropDownVerticalOffset(int offset) {
    }

    public int getDropDownVerticalOffset() {
        return 0;
    }

    public void setDropDownHorizontalOffset(int offset) {
    }

    public int getDropDownHorizontalOffset() {
        return 0;
    }
}
