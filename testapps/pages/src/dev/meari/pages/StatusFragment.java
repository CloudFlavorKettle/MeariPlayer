package dev.meari.pages;

import android.app.Fragment;
import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.TextView;

/** 화면 XML에 적혀 있는 조각: 일어난 일을 한 줄로 보여 준다. */
public class StatusFragment extends Fragment {
    private TextView text;
    private final StringBuilder log = new StringBuilder();

    @Override
    public View onCreateView(LayoutInflater inflater, ViewGroup container, Bundle saved) {
        text = new TextView(getActivity());
        text.setText("일:" + log);
        return text;
    }

    /** 일어난 일을 적는다. */
    void say(String what) {
        log.append(' ').append(what);
        if (text != null) {
            text.setText("일:" + log);
        }
    }

    /** 적어 둔 것을 지운다. */
    void clear() {
        log.setLength(0);
        if (text != null) {
            text.setText("일:");
        }
    }
}
