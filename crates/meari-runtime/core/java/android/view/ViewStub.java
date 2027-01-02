/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import android.content.res.TypedArray;
import android.util.AttributeSet;

/**
 * 나중에 화면 XML 하나로 바뀔 자리. 보이지 않고 자리도 차지하지 않다가, inflate()를 부르거나
 * 보이게 하면 부모 안의 자기 자리에 그 화면을 만들어 넣고 자기는 빠진다.
 */
public final class ViewStub extends View {
    /** 화면이 만들어졌을 때 알려 달라는 것. */
    public interface OnInflateListener {
        void onInflate(ViewStub stub, View inflated);
    }

    private int layoutResource;
    private int inflatedId = NO_ID;
    private View inflated;
    private LayoutInflater inflater;
    private OnInflateListener listener;

    public ViewStub(Context context) {
        this(context, 0);
    }

    public ViewStub(Context context, int layoutResource) {
        super(context);
        this.layoutResource = layoutResource;
        super.setVisibility(GONE);
    }

    public ViewStub(Context context, AttributeSet attrs) {
        this(context, attrs, 0);
    }

    public ViewStub(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs);
        // 번호가 작은 것부터: layout, inflatedId.
        TypedArray values = context.obtainStyledAttributes(attrs,
                new int[] {android.R.attr.layout, android.R.attr.inflatedId});
        layoutResource = values.getResourceId(0, 0);
        inflatedId = values.getResourceId(1, NO_ID);
        values.recycle();
        super.setVisibility(GONE);
    }

    public ViewStub(Context context, AttributeSet attrs, int defStyleAttr, int defStyleRes) {
        this(context, attrs, defStyleAttr);
    }

    public int getInflatedId() {
        return inflatedId;
    }

    public void setInflatedId(int inflatedId) {
        this.inflatedId = inflatedId;
    }

    public int getLayoutResource() {
        return layoutResource;
    }

    public void setLayoutResource(int layoutResource) {
        this.layoutResource = layoutResource;
    }

    public void setLayoutInflater(LayoutInflater inflater) {
        this.inflater = inflater;
    }

    public LayoutInflater getLayoutInflater() {
        return inflater;
    }

    public void setOnInflateListener(OnInflateListener listener) {
        this.listener = listener;
    }

    /** 보이게(또는 자리만 차지하게) 하면 화면을 만들고, 그 뒤로는 만든 화면에 전한다. */
    @Override
    public void setVisibility(int visibility) {
        if (inflated != null) {
            inflated.setVisibility(visibility);
        } else if (visibility == VISIBLE || visibility == INVISIBLE) {
            inflate().setVisibility(visibility);
        } else {
            super.setVisibility(visibility);
        }
    }

    /** 화면을 만들어 부모 안의 자기 자리에 넣는다. */
    public View inflate() {
        ViewParent viewParent = getParent();
        if (!(viewParent instanceof ViewGroup)) {
            throw new IllegalStateException("ViewStub must have a non-null ViewGroup viewParent");
        }
        if (layoutResource == 0) {
            throw new IllegalArgumentException("ViewStub must have a valid layoutResource");
        }
        ViewGroup parent = (ViewGroup) viewParent;
        LayoutInflater factory = inflater != null ? inflater : LayoutInflater.from(getContext());
        View view = factory.inflate(layoutResource, parent, false);
        if (inflatedId != NO_ID) {
            view.setId(inflatedId);
        }
        int index = parent.indexOfChild(this);
        ViewGroup.LayoutParams params = getLayoutParams();
        parent.removeView(this);
        if (params != null) {
            parent.addView(view, index, params);
        } else {
            parent.addView(view, index);
        }
        inflated = view;
        if (listener != null) {
            listener.onInflate(this, view);
        }
        return view;
    }
}
