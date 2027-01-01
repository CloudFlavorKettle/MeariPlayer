package dev.meari.stack;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;
import android.widget.HorizontalScrollView;
import android.widget.TextView;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.io.Serializable;
import java.math.BigDecimal;
import java.util.Stack;

/**
 * 메아리 테스트 앱: 쌓아 두고 셈하는 계산기.
 *
 * 숫자를 치고 "넣기"를 누르면 쌓이고, 셈 단추는 위의 둘을 꺼내 셈한 값을 쌓는다.
 * 확인하는 것: 격자 배치와 여러 칸 차지하기, 앱이 정하는 크기(onMeasure), 가로로 밀어 보기,
 * 창이 초점을 얻었다는 알림, 큰 수 계산(BigDecimal), 정규식(replaceAll), 그리고 닫을 때
 * 쌓인 값을 통째로 저장했다가(ObjectOutputStream) 다시 켤 때 되살리기.
 */
public class StackActivity extends Activity {
    /** 저장되는 상태: 쌓인 값들과 치고 있는 숫자. */
    static class State implements Serializable {
        private static final long serialVersionUID = 1L;
        Stack<BigDecimal> values = new Stack<BigDecimal>();
        StringBuilder typing = new StringBuilder();
        /** 저장하지 않는 것: 이번에 켠 뒤로 누른 횟수. */
        transient int presses;
    }

    private State state = new State();
    private TextView display;
    private int lines = 1;

    @Override
    public void onCreate(Bundle saved) {
        super.onCreate(saved);
        setContentView(R.layout.main);
        display = (TextView) findViewById(R.id.display);
        File file = new File(getFilesDir(), "state");
        if (file.exists()) {
            try {
                ObjectInputStream in = new ObjectInputStream(new FileInputStream(file));
                state = (State) in.readObject();
                in.close();
            } catch (Exception e) {
                state = new State();
            }
        }
        show();
    }

    /** 화면이 자리를 잡았다: 표시창에 몇 줄이 들어가는지 이제 알 수 있다. */
    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused) {
            lines = Math.max(1, findViewById(R.id.top).getHeight() / display.getLineHeight());
            show();
        }
    }

    @Override
    public void onPause() {
        super.onPause();
        try {
            ObjectOutputStream out =
                    new ObjectOutputStream(new FileOutputStream(new File(getFilesDir(), "state")));
            out.writeObject(state);
            out.close();
        } catch (Exception e) {
            display.setText("저장 실패: " + e);
        }
    }

    /** 단추가 눌렸다 (화면 XML의 onClick). 단추의 꼬리표가 무엇을 할지 말해 준다. */
    public void key(View view) {
        String tag = (String) view.getTag();
        state.presses++;
        if (tag.matches("[0-9]")) {
            state.typing.append(tag);
        } else if (tag.equals("push")) {
            push();
        } else {
            push();
            if (state.values.size() >= 2) {
                BigDecimal b = state.values.pop();
                BigDecimal a = state.values.pop();
                if (tag.equals("+")) {
                    state.values.push(a.add(b));
                } else if (tag.equals("*")) {
                    state.values.push(a.multiply(b));
                } else if (b.signum() != 0) {
                    state.values.push(a.divide(b, 6, BigDecimal.ROUND_HALF_EVEN));
                } else {
                    state.values.push(a);
                    state.values.push(b);
                }
            }
        }
        show();
    }

    private void push() {
        if (state.typing.length() > 0) {
            state.values.push(new BigDecimal(state.typing.toString()));
            state.typing.setLength(0);
        }
    }

    /** 표시창을 다시 쓴다: 쌓인 값들(아래가 최근)과 치고 있는 숫자. 세 자리마다 쉼표. */
    private void show() {
        StringBuilder text = new StringBuilder();
        for (BigDecimal value : state.values) {
            String plain = value.stripTrailingZeros().toPlainString();
            // 소수점 앞쪽에만 쉼표를 넣는다.
            String[] parts = plain.split("\\.");
            text.append(parts[0].replaceAll("(\\d)(?=(\\d{3})+$)", "$1,"));
            if (parts.length > 1) {
                text.append('.').append(parts[1]);
            }
            text.append('\n');
        }
        text.append(state.typing).append('_');
        display.setLines(lines);
        display.setText(text);
        ((HorizontalScrollView) findViewById(R.id.scroll)).fullScroll(View.FOCUS_RIGHT);
    }
}
