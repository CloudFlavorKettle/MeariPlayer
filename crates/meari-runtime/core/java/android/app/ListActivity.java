/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.os.Bundle;
import android.view.View;
import android.widget.AdapterView;
import android.widget.ListAdapter;
import android.widget.ListView;

/** 목록 하나가 화면 전체인 화면. */
public class ListActivity extends Activity {
    private ListView list;
    private ListAdapter adapter;

    private void ensureList() {
        if (list != null) {
            return;
        }
        // 앱이 화면을 정했으면 그 안의 목록(android.R.id.list)을 쓰고, 아니면 목록만 있는 화면.
        View found = findViewById(0x0102000a);
        if (found instanceof ListView) {
            list = (ListView) found;
        } else {
            list = new ListView(this);
            list.setId(0x0102000a);
            setContentView(list);
        }
        list.setOnItemClickListener(new AdapterView.OnItemClickListener() {
            public void onItemClick(AdapterView<?> parent, View view, int position, long id) {
                onListItemClick((ListView) parent, view, position, id);
            }
        });
        if (adapter != null) {
            list.setAdapter(adapter);
        }
    }

    protected void onListItemClick(ListView l, View v, int position, long id) {
    }

    public void setListAdapter(ListAdapter adapter) {
        this.adapter = adapter;
        ensureList();
        list.setAdapter(adapter);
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

    public int getSelectedItemPosition() {
        return -1;
    }

    public long getSelectedItemId() {
        return Long.MIN_VALUE;
    }
}
