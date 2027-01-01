/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.AdapterView;
import android.widget.ListAdapter;
import android.widget.ListView;

/** 목록 하나를 보여 주는 조각. */
public class ListFragment extends Fragment {
    private ListView list;
    private ListAdapter adapter;

    @Override
    public View onCreateView(LayoutInflater inflater, ViewGroup container,
            Bundle savedInstanceState) {
        ListView made = new ListView(getActivity());
        made.setId(0x0102000a);
        return made;
    }

    @Override
    public void onViewCreated(View view, Bundle savedInstanceState) {
        super.onViewCreated(view, savedInstanceState);
        ensureList();
    }

    @Override
    public void onDestroyView() {
        list = null;
        super.onDestroyView();
    }

    private void ensureList() {
        if (list != null) {
            return;
        }
        View root = getView();
        if (root == null) {
            throw new IllegalStateException("Content view not yet created");
        }
        View found = root instanceof ListView ? root : root.findViewById(0x0102000a);
        if (!(found instanceof ListView)) {
            throw new RuntimeException(
                    "Your content must have a ListView whose id attribute is "
                            + "'android.R.id.list'");
        }
        list = (ListView) found;
        list.setOnItemClickListener(new AdapterView.OnItemClickListener() {
            public void onItemClick(AdapterView<?> parent, View view, int position, long id) {
                onListItemClick((ListView) parent, view, position, id);
            }
        });
        if (adapter != null) {
            list.setAdapter(adapter);
        }
    }

    public void onListItemClick(ListView l, View v, int position, long id) {
    }

    public void setListAdapter(ListAdapter adapter) {
        this.adapter = adapter;
        if (list != null) {
            list.setAdapter(adapter);
        }
    }

    public ListAdapter getListAdapter() {
        return adapter;
    }

    public ListView getListView() {
        ensureList();
        return list;
    }

    public void setSelection(int position) {
        ensureList();
        list.setSelection(position);
    }

    public void setEmptyText(CharSequence text) {
    }

    public void setListShown(boolean shown) {
    }
}
