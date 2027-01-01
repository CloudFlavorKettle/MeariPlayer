package dev.meari.pages;

import android.app.Activity;
import android.app.Fragment;
import android.content.Intent;
import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.Menu;
import android.view.MenuInflater;
import android.view.MenuItem;
import android.view.View;
import android.view.ViewGroup;
import android.widget.TextView;

/** 코드로 넣고 바꾸는 조각: 쪽 하나. 자기 생명주기를 화면에 알린다. */
public class PageFragment extends Fragment {
    static PageFragment newInstance(int number) {
        PageFragment page = new PageFragment();
        Bundle args = new Bundle();
        args.putInt("number", number);
        page.setArguments(args);
        return page;
    }

    private int number() {
        return getArguments().getInt("number");
    }

    private void say(String what) {
        ((PagesActivity) getActivity()).say(number() + what);
    }

    @Override
    public void onAttach(Activity activity) {
        super.onAttach(activity);
        say("붙음");
    }

    @Override
    public void onCreate(Bundle saved) {
        super.onCreate(saved);
        setHasOptionsMenu(true);
        say("만듦");
    }

    @Override
    public View onCreateView(LayoutInflater inflater, ViewGroup container, Bundle saved) {
        View view = inflater.inflate(R.layout.page, container, false);
        ((TextView) view.findViewById(R.id.title)).setText(number() + "쪽");
        view.findViewById(R.id.pick).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                startActivityForResult(new Intent(getActivity(), PickActivity.class), 7);
            }
        });
        say("뷰");
        return view;
    }

    @Override
    public void onResume() {
        super.onResume();
        say("보임");
    }

    @Override
    public void onPause() {
        say("가림");
        super.onPause();
    }

    @Override
    public void onDestroyView() {
        say("뷰없앰");
        super.onDestroyView();
    }

    @Override
    public void onDestroy() {
        say("없앰");
        super.onDestroy();
    }

    @Override
    public void onHiddenChanged(boolean hidden) {
        say(hidden ? "숨음" : "나옴");
    }

    @Override
    public void onActivityResult(int requestCode, int resultCode, Intent data) {
        say("고름(" + requestCode + "," + (resultCode == Activity.RESULT_OK) + ","
                + data.getStringExtra("what") + ")");
    }

    @Override
    public void onCreateOptionsMenu(Menu menu, MenuInflater inflater) {
        menu.add(0, 100 + number(), 0, number() + "쪽 알리기");
    }

    @Override
    public boolean onOptionsItemSelected(MenuItem item) {
        if (item.getItemId() == 100 + number()) {
            say("메뉴");
            return true;
        }
        return false;
    }
}
