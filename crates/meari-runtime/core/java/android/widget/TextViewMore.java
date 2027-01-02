/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.res.ColorStateList;
import android.content.res.Configuration;
import android.graphics.PorterDuff;
import android.graphics.Rect;
import android.graphics.drawable.Drawable;
import android.text.Editable;
import android.text.InputFilter;
import android.text.method.KeyListener;
import android.text.method.MovementMethod;
import android.view.ActionMode;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import dev.meari.android.Host;
import java.util.Locale;

/**
 * 런타임이 Rust로 구현한 TextView에 덧붙이는 메서드들 (`Runtime::graft`). 글자 곁의 그림, 줄 사이,
 * 그림자 같은 꾸밈은 메아리가 그리지 않으므로 값을 기억해 두었다가 그대로 돌려주기만 한다.
 */
public final class TextViewMore {
    static final int TAG_STATE = 0x00AE0020;

    private TextViewMore() {
    }

    static final class State {
        int maxLines = Integer.MAX_VALUE;
        int minLines;
        int minEms = -1;
        int maxEms = -1;
        float letterSpacing;
        float textScaleX = 1f;
        float spacingExtra;
        float spacingMultiplier = 1f;
        int breakStrategy;
        int hyphenation;
        boolean linksClickable = true;
        boolean includeFontPadding = true;
        int drawablePadding;
        Drawable[] drawables = new Drawable[4];
        ColorStateList drawableTint;
        PorterDuff.Mode drawableTintMode;
        ColorStateList hintColors;
        ColorStateList linkColors;
        Locale locale;
        KeyListener keyListener;
        ActionMode.Callback selectionCallback;
        ActionMode.Callback insertionCallback;
        InputFilter[] filters = new InputFilter[0];
        Editable.Factory editableFactory;
        CharSequence error;
        String privateImeOptions;
        CharSequence imeActionLabel;
        int imeActionId;
        int paintFlags = 0x101;
        float shadowRadius;
        float shadowDx;
        float shadowDy;
        int shadowColor;
        int highlightColor = 0x6633B5E5;
        int autoLinkMask;
    }

    static State state(TextView v) {
        State s = (State) v.getTag(TAG_STATE);
        if (s == null) {
            s = new State();
            v.setTag(TAG_STATE, s);
        }
        return s;
    }

    private static void quiet(String what) {
        Host.notice("TextView." + what + " (기억만 함)");
    }

    // ---- 줄 ----

    public static void setMaxLines(TextView v, int maxLines) { state(v).maxLines = maxLines; quiet("setMaxLines"); }
    public static int getMaxLines(TextView v) { State s = state(v); return s.maxLines == Integer.MAX_VALUE ? -1 : s.maxLines; }
    public static void setMinLines(TextView v, int minLines) { state(v).minLines = minLines; quiet("setMinLines"); }
    public static int getMinLines(TextView v) { return state(v).minLines; }
    public static void setMinEms(TextView v, int minEms) { state(v).minEms = minEms; }
    public static void setMaxEms(TextView v, int maxEms) { state(v).maxEms = maxEms; }
    public static void setLineSpacing(TextView v, float add, float mult) {
        State s = state(v);
        s.spacingExtra = add;
        s.spacingMultiplier = mult;
        quiet("setLineSpacing");
    }
    public static float getLineSpacingExtra(TextView v) { return state(v).spacingExtra; }
    public static float getLineSpacingMultiplier(TextView v) { return state(v).spacingMultiplier; }
    public static void setIncludeFontPadding(TextView v, boolean includepad) { state(v).includeFontPadding = includepad; }
    public static boolean getIncludeFontPadding(TextView v) { return state(v).includeFontPadding; }
    public static void setBreakStrategy(TextView v, int breakStrategy) { state(v).breakStrategy = breakStrategy; }
    public static int getBreakStrategy(TextView v) { return state(v).breakStrategy; }
    public static void setHyphenationFrequency(TextView v, int frequency) { state(v).hyphenation = frequency; }
    public static int getHyphenationFrequency(TextView v) { return state(v).hyphenation; }
    public static void setLetterSpacing(TextView v, float letterSpacing) { state(v).letterSpacing = letterSpacing; quiet("setLetterSpacing"); }
    public static float getLetterSpacing(TextView v) { return state(v).letterSpacing; }
    public static void setTextScaleX(TextView v, float size) { state(v).textScaleX = size; quiet("setTextScaleX"); }
    public static float getTextScaleX(TextView v) { return state(v).textScaleX; }
    public static int getLineBounds(TextView v, int line, Rect bounds) {
        int height = v.getLineHeight();
        if (bounds != null) {
            bounds.set(v.getPaddingLeft(), v.getPaddingTop() + line * height,
                    v.getWidth() - v.getPaddingRight(), v.getPaddingTop() + (line + 1) * height);
        }
        return v.getPaddingTop() + line * height + (int) (height * 0.8f);
    }
    public static int getOffsetForPosition(TextView v, float x, float y) { return 0; }
    public static void setMarqueeRepeatLimit(TextView v, int marqueeLimit) { }

    // ---- 글자 곁의 그림: 그리지 않는다 ----

    public static void setCompoundDrawables(TextView v, Drawable left, Drawable top, Drawable right, Drawable bottom) {
        Drawable[] d = state(v).drawables;
        d[0] = left;
        d[1] = top;
        d[2] = right;
        d[3] = bottom;
        if (left != null || top != null || right != null || bottom != null) {
            Host.notice("TextView.setCompoundDrawables (글자 곁의 그림은 그리지 않음)");
        }
    }
    public static void setCompoundDrawablesWithIntrinsicBounds(TextView v, Drawable left, Drawable top, Drawable right, Drawable bottom) {
        setCompoundDrawables(v, left, top, right, bottom);
    }
    public static void setCompoundDrawablesWithIntrinsicBounds(TextView v, int left, int top, int right, int bottom) {
        android.content.Context c = v.getContext();
        setCompoundDrawables(v, left != 0 ? c.getDrawable(left) : null, top != 0 ? c.getDrawable(top) : null,
                right != 0 ? c.getDrawable(right) : null, bottom != 0 ? c.getDrawable(bottom) : null);
    }
    public static void setCompoundDrawablesRelative(TextView v, Drawable start, Drawable top, Drawable end, Drawable bottom) {
        setCompoundDrawables(v, start, top, end, bottom);
    }
    public static void setCompoundDrawablesRelativeWithIntrinsicBounds(TextView v, Drawable start, Drawable top, Drawable end, Drawable bottom) {
        setCompoundDrawables(v, start, top, end, bottom);
    }
    public static void setCompoundDrawablesRelativeWithIntrinsicBounds(TextView v, int start, int top, int end, int bottom) {
        setCompoundDrawablesWithIntrinsicBounds(v, start, top, end, bottom);
    }
    public static Drawable[] getCompoundDrawables(TextView v) { return state(v).drawables.clone(); }
    public static Drawable[] getCompoundDrawablesRelative(TextView v) { return state(v).drawables.clone(); }
    public static void setCompoundDrawablePadding(TextView v, int pad) { state(v).drawablePadding = pad; }
    public static int getCompoundDrawablePadding(TextView v) { return state(v).drawablePadding; }
    public static void setCompoundDrawableTintList(TextView v, ColorStateList tint) { state(v).drawableTint = tint; }
    public static ColorStateList getCompoundDrawableTintList(TextView v) { return state(v).drawableTint; }
    public static void setCompoundDrawableTintMode(TextView v, PorterDuff.Mode tintMode) { state(v).drawableTintMode = tintMode; }
    public static PorterDuff.Mode getCompoundDrawableTintMode(TextView v) { return state(v).drawableTintMode; }
    public static int getCompoundPaddingLeft(TextView v) { return v.getPaddingLeft(); }
    public static int getCompoundPaddingTop(TextView v) { return v.getPaddingTop(); }
    public static int getCompoundPaddingRight(TextView v) { return v.getPaddingRight(); }
    public static int getCompoundPaddingBottom(TextView v) { return v.getPaddingBottom(); }
    public static int getTotalPaddingLeft(TextView v) { return v.getPaddingLeft(); }
    public static int getTotalPaddingTop(TextView v) { return v.getPaddingTop(); }
    public static int getTotalPaddingRight(TextView v) { return v.getPaddingRight(); }
    public static int getTotalPaddingBottom(TextView v) { return v.getPaddingBottom(); }
    public static int getExtendedPaddingTop(TextView v) { return v.getPaddingTop(); }
    public static int getExtendedPaddingBottom(TextView v) { return v.getPaddingBottom(); }

    // ---- 색과 꾸밈 ----

    public static void setHintTextColor(TextView v, ColorStateList colors) {
        state(v).hintColors = colors;
        if (colors != null) {
            v.setHintTextColor(colors.getDefaultColor());
        }
    }
    public static ColorStateList getHintTextColors(TextView v) {
        ColorStateList c = state(v).hintColors;
        return c != null ? c : ColorStateList.valueOf(v.getCurrentHintTextColor());
    }
    public static void setLinkTextColor(TextView v, int color) { state(v).linkColors = ColorStateList.valueOf(color); }
    public static void setLinkTextColor(TextView v, ColorStateList colors) { state(v).linkColors = colors; }
    public static ColorStateList getLinkTextColors(TextView v) { return state(v).linkColors; }
    public static void setLinksClickable(TextView v, boolean whether) { state(v).linksClickable = whether; }
    public static boolean getLinksClickable(TextView v) { return state(v).linksClickable; }
    public static void setAutoLinkMask(TextView v, int mask) { state(v).autoLinkMask = mask; }
    public static int getAutoLinkMask(TextView v) { return state(v).autoLinkMask; }
    public static void setHighlightColor(TextView v, int color) { state(v).highlightColor = color; }
    public static int getHighlightColor(TextView v) { return state(v).highlightColor; }
    public static void setShadowLayer(TextView v, float radius, float dx, float dy, int color) {
        State s = state(v);
        s.shadowRadius = radius;
        s.shadowDx = dx;
        s.shadowDy = dy;
        s.shadowColor = color;
    }
    public static float getShadowRadius(TextView v) { return state(v).shadowRadius; }
    public static float getShadowDx(TextView v) { return state(v).shadowDx; }
    public static float getShadowDy(TextView v) { return state(v).shadowDy; }
    public static int getShadowColor(TextView v) { return state(v).shadowColor; }
    public static int getPaintFlags(TextView v) { return state(v).paintFlags; }
    public static void setPaintFlags(TextView v, int flags) { state(v).paintFlags = flags; }
    public static void setTextLocale(TextView v, Locale locale) { state(v).locale = locale; }
    public static Locale getTextLocale(TextView v) {
        Locale l = state(v).locale;
        return l != null ? l : Locale.getDefault();
    }
    public static int getMinWidth(TextView v) { return v.getMinimumWidth(); }
    public static int getMinHeight(TextView v) { return v.getMinimumHeight(); }

    // ---- 글 고치기 ----

    public static MovementMethod getMovementMethod(TextView v) { return null; }
    public static KeyListener getKeyListener(TextView v) { return state(v).keyListener; }
    public static void setKeyListener(TextView v, KeyListener input) { state(v).keyListener = input; }
    public static InputFilter[] getFilters(TextView v) { return state(v).filters; }
    public static void setEditableFactory(TextView v, Editable.Factory factory) { state(v).editableFactory = factory; }
    public static void setSpannableFactory(TextView v, android.text.Spannable.Factory factory) { }
    public static void beginBatchEdit(TextView v) { }
    public static void endBatchEdit(TextView v) { }
    public static void onBeginBatchEdit(TextView v) { }
    public static void onEndBatchEdit(TextView v) { }
    public static void onTextChanged(TextView v, CharSequence text, int start, int lengthBefore, int lengthAfter) { }
    public static void onSelectionChanged(TextView v, int selStart, int selEnd) { }
    public static boolean onTextContextMenuItem(TextView v, int id) { return false; }
    public static boolean hasSelection(TextView v) { return false; }
    public static void setSelectAllOnFocus(TextView v, boolean selectAllOnFocus) { }
    public static void setShowSoftInputOnFocus(TextView v, boolean show) { }
    public static void setText(TextView v, char[] text, int start, int len) { v.setText(new String(text, start, len)); }
    public static void setCustomSelectionActionModeCallback(TextView v, ActionMode.Callback callback) { state(v).selectionCallback = callback; }
    public static ActionMode.Callback getCustomSelectionActionModeCallback(TextView v) { return state(v).selectionCallback; }
    public static void setCustomInsertionActionModeCallback(TextView v, ActionMode.Callback callback) { state(v).insertionCallback = callback; }
    public static ActionMode.Callback getCustomInsertionActionModeCallback(TextView v) { return state(v).insertionCallback; }
    public static void setError(TextView v, CharSequence error) {
        state(v).error = error;
        if (error != null) {
            Host.notice("TextView.setError (오류 표시는 보이지 않음): " + error);
        }
    }
    public static void setError(TextView v, CharSequence error, Drawable icon) { setError(v, error); }
    public static CharSequence getError(TextView v) { return state(v).error; }

    // ---- 화면 키보드: 없다 ----

    public static boolean onCheckIsTextEditor(TextView v) { return v instanceof EditText; }
    public static InputConnection onCreateInputConnection(TextView v, EditorInfo outAttrs) { return null; }
    public static void setPrivateImeOptions(TextView v, String type) { state(v).privateImeOptions = type; }
    public static String getPrivateImeOptions(TextView v) { return state(v).privateImeOptions; }
    public static void setImeActionLabel(TextView v, CharSequence label, int actionId) {
        State s = state(v);
        s.imeActionLabel = label;
        s.imeActionId = actionId;
    }
    public static CharSequence getImeActionLabel(TextView v) { return state(v).imeActionLabel; }
    public static int getImeActionId(TextView v) { return state(v).imeActionId; }
    public static void onConfigurationChanged(TextView v, Configuration newConfig) { }

    // ---- 자리에 맞춰 글자 크기를 스스로 바꾸기: 없다. 기억만 하고 크기는 그대로다. ----

    public static void setAutoSizeTextTypeWithDefaults(TextView v, int autoSizeTextType) {
        quiet("setAutoSizeTextTypeWithDefaults");
    }

    public static void setAutoSizeTextTypeUniformWithConfiguration(TextView v, int min, int max,
            int step, int unit) {
        quiet("setAutoSizeTextTypeUniformWithConfiguration");
    }

    public static void setAutoSizeTextTypeUniformWithPresetSizes(TextView v, int[] presetSizes, int unit) {
        quiet("setAutoSizeTextTypeUniformWithPresetSizes");
    }

    public static int getAutoSizeTextType(TextView v) { return 0; }
    public static int getAutoSizeStepGranularity(TextView v) { return -1; }
    public static int getAutoSizeMinTextSize(TextView v) { return -1; }
    public static int getAutoSizeMaxTextSize(TextView v) { return -1; }
    public static int[] getAutoSizeTextAvailableSizes(TextView v) { return new int[0]; }

    // ---- 너비를 "M" 글자 몇 개만큼으로: 글자 크기로 어림한다 ----

    public static void setTextClassifier(TextView v,
            android.view.textclassifier.TextClassifier classifier) {
    }

    public static android.view.textclassifier.TextClassifier getTextClassifier(TextView v) {
        return android.view.textclassifier.TextClassifier.NO_OP;
    }

    public static void setEms(TextView v, int ems) {
        v.setWidth(Math.round(ems * v.getTextSize()));
    }
}
