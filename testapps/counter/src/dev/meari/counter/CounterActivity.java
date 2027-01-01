package dev.meari.counter;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.io.BufferedReader;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.Writer;

/**
 * 파일 저장 테스트 앱: 버튼을 누른 횟수를 앱의 저장 폴더에 적어 두고, 다시 켜면
 * 이어서 센다.
 */
public class CounterActivity extends Activity {
    private static final String FILE = "count.txt";

    private TextView label;
    private int count;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        count = load();

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);

        label = new TextView(this);
        label.setText(count == 0 ? "처음 오셨네요" : "지금까지 " + count + "번");
        root.addView(label);

        Button button = new Button(this);
        button.setText("하나 더");
        button.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                count++;
                label.setText(save() ? "지금까지 " + count + "번" : "저장하지 못했어요");
            }
        });
        root.addView(button);

        setContentView(root);
    }

    /** 저장해 둔 횟수. 파일이 없거나 내용이 이상하면 0. */
    private int load() {
        try {
            BufferedReader reader =
                    new BufferedReader(new InputStreamReader(openFileInput(FILE), "UTF-8"));
            try {
                return Integer.parseInt(reader.readLine().trim());
            } finally {
                reader.close();
            }
        } catch (FileNotFoundException e) {
            return 0;
        } catch (IOException e) {
            return 0;
        } catch (RuntimeException e) {
            return 0;
        }
    }

    private boolean save() {
        try {
            Writer writer = new OutputStreamWriter(openFileOutput(FILE, MODE_PRIVATE), "UTF-8");
            try {
                writer.write(count + "\n");
            } finally {
                writer.close();
            }
            return true;
        } catch (IOException e) {
            return false;
        }
    }
}
