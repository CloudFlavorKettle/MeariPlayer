/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.text.Editable;
import android.text.TextWatcher;
import android.util.AttributeSet;
import android.view.KeyEvent;
import android.view.View;

/**
 * 찾기 창: 찾을 말을 치는 입력창 하나다. 글이 바뀔 때와 Enter를 누를 때 앱에 알린다. 접혀 있다가
 * 돋보기를 누르면 펴지는 모양은 없다: 언제나 펴져 있다.
 */
public class SearchView extends LinearLayout {
    public interface OnQueryTextListener {
        boolean onQueryTextSubmit(String query);

        boolean onQueryTextChange(String newText);
    }

    public interface OnCloseListener {
        boolean onClose();
    }

    public interface OnSuggestionListener {
        boolean onSuggestionSelect(int position);

        boolean onSuggestionClick(int position);
    }

    private final EditText input;
    private OnQueryTextListener listener;
    private OnCloseListener closeListener;
    private boolean iconified;
    private boolean quiet;

    public SearchView(Context context) {
        this(context, null);
    }

    public SearchView(Context context, AttributeSet attrs) {
        this(context, attrs, 0);
    }

    public SearchView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs);
        input = new EditText(context);
        input.setSingleLine(true);
        addView(input, new LinearLayout.LayoutParams(0, -2, 1f));
        input.addTextChangedListener(new TextWatcher() {
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {
            }

            public void onTextChanged(CharSequence s, int start, int before, int count) {
            }

            public void afterTextChanged(Editable s) {
                if (!quiet && listener != null) {
                    listener.onQueryTextChange(s.toString());
                }
            }
        });
        input.setOnEditorActionListener(new TextView.OnEditorActionListener() {
            public boolean onEditorAction(TextView v, int actionId, KeyEvent event) {
                submit();
                return true;
            }
        });
    }

    private void submit() {
        if (listener != null) {
            listener.onQueryTextSubmit(input.getText().toString());
        }
    }

    public void setOnQueryTextListener(OnQueryTextListener listener) {
        this.listener = listener;
    }

    public void setOnCloseListener(OnCloseListener listener) {
        closeListener = listener;
    }

    public void setOnSuggestionListener(OnSuggestionListener listener) {
    }

    public void setOnSearchClickListener(OnClickListener listener) {
    }

    public void setOnQueryTextFocusChangeListener(OnFocusChangeListener listener) {
    }

    public CharSequence getQuery() {
        return input.getText();
    }

    public void setQuery(CharSequence query, boolean submit) {
        quiet = true;
        input.setText(query == null ? "" : query);
        quiet = false;
        if (listener != null) {
            listener.onQueryTextChange(input.getText().toString());
        }
        if (submit && query != null && query.length() > 0) {
            submit();
        }
    }

    public void setQueryHint(CharSequence hint) {
        input.setHint(hint);
    }

    public CharSequence getQueryHint() {
        return input.getHint();
    }

    public void setIconifiedByDefault(boolean iconified) {
    }

    public boolean isIconfiedByDefault() {
        return false;
    }

    public void setIconified(boolean iconify) {
        if (iconify && !iconified && closeListener != null && closeListener.onClose()) {
            return;
        }
        iconified = iconify;
        if (iconify) {
            setQuery("", false);
        }
    }

    public boolean isIconified() {
        return iconified;
    }

    public void setSubmitButtonEnabled(boolean enabled) {
    }

    public boolean isSubmitButtonEnabled() {
        return false;
    }

    public void setQueryRefinementEnabled(boolean enable) {
    }

    public void setSearchableInfo(android.app.SearchableInfo searchable) {
    }

    public void setSuggestionsAdapter(CursorAdapter adapter) {
    }

    public CursorAdapter getSuggestionsAdapter() {
        return null;
    }

    public void setImeOptions(int imeOptions) {
    }

    public int getImeOptions() {
        return 0;
    }

    public void setInputType(int inputType) {
        input.setInputType(inputType);
    }

    public int getInputType() {
        return input.getInputType();
    }

    public void setMaxWidth(int maxpixels) {
    }

    public int getMaxWidth() {
        return 0;
    }

    public void onActionViewExpanded() {
        iconified = false;
    }

    public void onActionViewCollapsed() {
        setQuery("", false);
        iconified = true;
    }
}
