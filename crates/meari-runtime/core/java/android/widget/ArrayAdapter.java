/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.view.View;
import android.view.ViewGroup;
import dev.meari.android.Host;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collection;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

/** 목록(List나 배열)의 항목을 글자 뷰 하나씩으로 보여 주는 어댑터. */
public class ArrayAdapter<T> extends BaseAdapter implements Filterable {
    private final Context context;
    private final int resource;
    private int dropDownResource;
    private final int fieldId;
    private List<T> objects;
    private boolean notifyOnChange = true;

    public ArrayAdapter(Context context, int resource) {
        this(context, resource, 0, new ArrayList<T>());
    }

    public ArrayAdapter(Context context, int resource, int textViewResourceId) {
        this(context, resource, textViewResourceId, new ArrayList<T>());
    }

    public ArrayAdapter(Context context, int resource, T[] objects) {
        this(context, resource, 0, Arrays.asList(objects));
    }

    public ArrayAdapter(Context context, int resource, int textViewResourceId, T[] objects) {
        this(context, resource, textViewResourceId, Arrays.asList(objects));
    }

    public ArrayAdapter(Context context, int resource, List<T> objects) {
        this(context, resource, 0, objects);
    }

    public ArrayAdapter(Context context, int resource, int textViewResourceId, List<T> objects) {
        this.context = context;
        this.resource = resource;
        this.dropDownResource = resource;
        this.fieldId = textViewResourceId;
        this.objects = objects;
    }

    public static ArrayAdapter<CharSequence> createFromResource(
            Context context, int textArrayResId, int textViewResId) {
        String[] texts = context.getResources().getStringArray(textArrayResId);
        return new ArrayAdapter<CharSequence>(context, textViewResId, 0, texts);
    }

    public void add(T object) {
        objects.add(object);
        changed();
    }

    public void addAll(Collection<? extends T> collection) {
        objects.addAll(collection);
        changed();
    }

    public void addAll(T... items) {
        Collections.addAll(objects, items);
        changed();
    }

    public void insert(T object, int index) {
        objects.add(index, object);
        changed();
    }

    public void remove(T object) {
        objects.remove(object);
        changed();
    }

    public void clear() {
        objects.clear();
        changed();
    }

    public void sort(Comparator<? super T> comparator) {
        Collections.sort(objects, comparator);
        changed();
    }

    /** 거르기 전의 목록 (한 번이라도 걸렀을 때만 있다). */
    private List<T> unfiltered;
    private Filter filter;

    /** 글로 거르기: 항목을 글로 바꾼 것이 그 글로 시작하거나, 그 안의 낱말이 그 글로 시작하는 것만 남긴다. */
    @Override
    public Filter getFilter() {
        if (filter == null) {
            filter = new Filter() {
                @Override
                protected FilterResults performFiltering(CharSequence prefix) {
                    if (unfiltered == null) {
                        unfiltered = new java.util.ArrayList<T>(objects);
                    }
                    java.util.ArrayList<T> kept = new java.util.ArrayList<T>();
                    String wanted = prefix == null ? "" : prefix.toString().toLowerCase();
                    for (int i = 0; i < unfiltered.size(); i++) {
                        T item = unfiltered.get(i);
                        String text = String.valueOf(item).toLowerCase();
                        boolean match = wanted.length() == 0 || text.startsWith(wanted);
                        if (!match) {
                            String[] words = text.split(" ");
                            for (int k = 0; k < words.length && !match; k++) {
                                match = words[k].startsWith(wanted);
                            }
                        }
                        if (match) {
                            kept.add(item);
                        }
                    }
                    FilterResults results = new FilterResults();
                    results.values = kept;
                    results.count = kept.size();
                    return results;
                }

                @Override
                @SuppressWarnings("unchecked")
                protected void publishResults(CharSequence constraint, FilterResults results) {
                    objects = (List<T>) results.values;
                    notifyDataSetChanged();
                }
            };
        }
        return filter;
    }

    private void changed() {
        if (notifyOnChange) {
            notifyDataSetChanged();
        }
    }

    @Override
    public void notifyDataSetChanged() {
        super.notifyDataSetChanged();
        notifyOnChange = true;
    }

    public void setNotifyOnChange(boolean notifyOnChange) {
        this.notifyOnChange = notifyOnChange;
    }

    public Context getContext() {
        return context;
    }

    public int getCount() {
        return objects.size();
    }

    public T getItem(int position) {
        return objects.get(position);
    }

    public int getPosition(T item) {
        return objects.indexOf(item);
    }

    public long getItemId(int position) {
        return position;
    }

    public void setDropDownViewResource(int resource) {
        this.dropDownResource = resource;
    }

    public View getView(int position, View convertView, ViewGroup parent) {
        return row(position, convertView, resource);
    }

    @Override
    public View getDropDownView(int position, View convertView, ViewGroup parent) {
        return row(position, convertView, dropDownResource);
    }

    private View row(int position, View convertView, int layout) {
        View view = convertView != null ? convertView : Host.inflateRow(context, layout);
        TextView text;
        if (fieldId == 0) {
            if (!(view instanceof TextView)) {
                throw new IllegalStateException(
                        "ArrayAdapter requires the resource ID to be a TextView");
            }
            text = (TextView) view;
        } else {
            text = (TextView) view.findViewById(fieldId);
            if (text == null) {
                throw new IllegalStateException(
                        "ArrayAdapter: 화면 XML에 글자 뷰(번호 " + fieldId + ")가 없습니다");
            }
        }
        T item = getItem(position);
        if (item instanceof CharSequence) {
            text.setText((CharSequence) item);
        } else {
            text.setText(String.valueOf(item));
        }
        return view;
    }
}
