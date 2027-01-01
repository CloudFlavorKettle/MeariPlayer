/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.view.View;
import android.view.ViewGroup;
import dev.meari.android.Host;
import java.util.List;
import java.util.Map;

/**
 * 이름표가 붙은 값 묶음(Map)들의 목록을 항목으로 보여 주는 어댑터. 항목마다 화면 XML 하나를
 * 만들고, 정해 준 이름의 값을 정해 준 번호의 뷰에 넣는다 (글자 뷰에는 글, 그림 뷰에는 그림
 * 번호, 켜고 끄는 뷰에는 참·거짓).
 */
public class SimpleAdapter extends BaseAdapter {
    public interface ViewBinder {
        /** 값을 직접 넣었으면 true. false면 어댑터가 하던 대로 넣는다. */
        boolean setViewValue(View view, Object data, String textRepresentation);
    }

    private final Context context;
    private final List<? extends Map<String, ?>> data;
    private final int resource;
    private int dropDownResource;
    private final String[] from;
    private final int[] to;
    private ViewBinder viewBinder;

    public SimpleAdapter(Context context, List<? extends Map<String, ?>> data, int resource,
            String[] from, int[] to) {
        this.context = context;
        this.data = data;
        this.resource = resource;
        this.dropDownResource = resource;
        this.from = from;
        this.to = to;
    }

    public int getCount() {
        return data.size();
    }

    public Object getItem(int position) {
        return data.get(position);
    }

    public long getItemId(int position) {
        return position;
    }

    public View getView(int position, View convertView, ViewGroup parent) {
        return make(position, convertView, resource);
    }

    @Override
    public View getDropDownView(int position, View convertView, ViewGroup parent) {
        return make(position, convertView, dropDownResource);
    }

    public void setDropDownViewResource(int resource) {
        this.dropDownResource = resource;
    }

    private View make(int position, View convertView, int layout) {
        View view = convertView != null ? convertView : Host.inflate(context, layout);
        Map<String, ?> values = data.get(position);
        if (values == null) {
            return view;
        }
        for (int i = 0; i < to.length; i++) {
            View target = view.findViewById(to[i]);
            if (target == null) {
                continue;
            }
            Object value = values.get(from[i]);
            String text = value == null ? "" : value.toString();
            if (viewBinder != null && viewBinder.setViewValue(target, value, text)) {
                continue;
            }
            if (target instanceof Checkable) {
                if (value instanceof Boolean) {
                    ((Checkable) target).setChecked(((Boolean) value).booleanValue());
                } else if (target instanceof TextView) {
                    setViewText((TextView) target, text);
                } else {
                    throw new IllegalStateException(target.getClass().getName()
                            + " should be bound to a Boolean, not a "
                            + (value == null ? "<unknown type>" : value.getClass().getName()));
                }
            } else if (target instanceof TextView) {
                setViewText((TextView) target, text);
            } else if (target instanceof ImageView) {
                if (value instanceof Integer) {
                    setViewImage((ImageView) target, ((Integer) value).intValue());
                } else {
                    setViewImage((ImageView) target, text);
                }
            } else {
                throw new IllegalStateException(target.getClass().getName()
                        + " is not a view that can be bounds by this SimpleAdapter");
            }
        }
        return view;
    }

    public ViewBinder getViewBinder() {
        return viewBinder;
    }

    public void setViewBinder(ViewBinder viewBinder) {
        this.viewBinder = viewBinder;
    }

    public void setViewImage(ImageView view, int value) {
        view.setImageResource(value);
    }

    /** 글로 적힌 그림: 번호이면 그 리소스다. 파일 주소는 읽지 못한다. */
    public void setViewImage(ImageView view, String value) {
        try {
            view.setImageResource(Integer.parseInt(value));
        } catch (NumberFormatException e) {
            Host.notice("SimpleAdapter.setViewImage(\"" + value + "\") (주소로 된 그림은 없음)");
        }
    }

    public void setViewText(TextView view, String text) {
        view.setText(text);
    }
}
