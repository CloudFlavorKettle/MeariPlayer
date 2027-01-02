/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

/** 여러 움직임을 함께, 또는 차례로 돌리는 묶음. */
public final class AnimatorSet extends Animator {
    /** 묶음 안의 움직임 하나와, 그것이 기다리는 것들. */
    private static final class Node {
        Animator animator;
        /** 이것들이 모두 끝나야 시작한다. */
        ArrayList<Node> after = new ArrayList<Node>();
        /** 이것들이 시작할 때 함께 시작한다. */
        ArrayList<Node> with = new ArrayList<Node>();
        boolean begun;
        boolean ended;
    }

    private final ArrayList<Node> nodes = new ArrayList<Node>();
    private long duration = -1;
    private long startDelay;
    private TimeInterpolator interpolator;
    private boolean started;
    private boolean ending;
    private android.os.Handler handler;
    private int run;

    private Node node(Animator animator) {
        for (int i = 0; i < nodes.size(); i++) {
            if (nodes.get(i).animator == animator) {
                return nodes.get(i);
            }
        }
        Node made = new Node();
        made.animator = animator;
        nodes.add(made);
        return made;
    }

    public void playTogether(Animator... items) {
        if (items == null) {
            return;
        }
        for (int i = 0; i < items.length; i++) {
            Node made = node(items[i]);
            if (i > 0) {
                node(items[0]).with.add(made);
            }
        }
    }

    public void playTogether(Collection<Animator> items) {
        playTogether(items.toArray(new Animator[items.size()]));
    }

    public void playSequentially(Animator... items) {
        if (items == null) {
            return;
        }
        for (int i = 0; i < items.length; i++) {
            Node made = node(items[i]);
            if (i > 0) {
                made.after.add(node(items[i - 1]));
            }
        }
    }

    public void playSequentially(List<Animator> items) {
        playSequentially(items.toArray(new Animator[items.size()]));
    }

    public Builder play(Animator anim) {
        return anim == null ? null : new Builder(node(anim));
    }

    /** play(a).with(b).before(c).after(d) 꼴로 차례를 적는다. */
    public class Builder {
        private final Node current;

        Builder(Node current) {
            this.current = current;
        }

        public Builder with(Animator anim) {
            current.with.add(node(anim));
            return this;
        }

        public Builder before(Animator anim) {
            node(anim).after.add(current);
            return this;
        }

        public Builder after(Animator anim) {
            current.after.add(node(anim));
            return this;
        }

        public Builder after(long delay) {
            ValueAnimator wait = ValueAnimator.ofFloat(0f, 1f);
            wait.setDuration(delay);
            return after(wait);
        }
    }

    public ArrayList<Animator> getChildAnimations() {
        ArrayList<Animator> list = new ArrayList<Animator>();
        for (int i = 0; i < nodes.size(); i++) {
            list.add(nodes.get(i).animator);
        }
        return list;
    }

    public void setTarget(Object target) {
        for (int i = 0; i < nodes.size(); i++) {
            nodes.get(i).animator.setTarget(target);
        }
    }

    public void setInterpolator(TimeInterpolator interpolator) {
        this.interpolator = interpolator;
    }

    public TimeInterpolator getInterpolator() {
        return interpolator;
    }

    public AnimatorSet setDuration(long duration) {
        if (duration < 0) {
            throw new IllegalArgumentException("duration must be a value of zero or greater");
        }
        this.duration = duration;
        return this;
    }

    public long getDuration() {
        return duration;
    }

    public long getStartDelay() {
        return startDelay;
    }

    public void setStartDelay(long startDelay) {
        this.startDelay = startDelay < 0 ? 0 : startDelay;
    }

    public boolean isRunning() {
        return started;
    }

    public boolean isStarted() {
        return started;
    }

    public void start() {
        run++;
        started = true;
        ending = false;
        paused = false;
        for (int i = 0; i < nodes.size(); i++) {
            Node node = nodes.get(i);
            node.begun = false;
            node.ended = false;
            if (duration >= 0) {
                node.animator.setDuration(duration);
            }
            if (interpolator != null) {
                node.animator.setInterpolator(interpolator);
            }
        }
        tell(0);
        if (!started) {
            return;
        }
        if (startDelay > 0) {
            if (handler == null) {
                handler = new android.os.Handler(android.os.Looper.getMainLooper());
            }
            final int mine = run;
            handler.postDelayed(new Runnable() {
                public void run() {
                    if (mine == run && started) {
                        advance();
                    }
                }
            }, startDelay);
        } else {
            advance();
        }
    }

    /** 기다리는 것이 모두 끝난 움직임들을 시작한다. 다 끝났으면 묶음도 끝난다. */
    private void advance() {
        if (!started || ending) {
            return;
        }
        boolean moved = true;
        while (moved && started) {
            moved = false;
            for (int i = 0; i < nodes.size() && started; i++) {
                Node node = nodes.get(i);
                if (!node.begun && ready(node)) {
                    begin(node);
                    moved = true;
                }
            }
        }
        if (!started) {
            return;
        }
        for (int i = 0; i < nodes.size(); i++) {
            if (!nodes.get(i).ended) {
                return;
            }
        }
        started = false;
        run++;
        tell(1);
    }

    private boolean ready(Node node) {
        for (int i = 0; i < node.after.size(); i++) {
            if (!node.after.get(i).ended) {
                return false;
            }
        }
        // 누군가와 함께 시작하기로 한 것은 그쪽이 시작할 때 시작한다.
        for (int i = 0; i < nodes.size(); i++) {
            Node other = nodes.get(i);
            if (other != node && other.with.contains(node) && !other.begun) {
                return false;
            }
        }
        return true;
    }

    private void begin(final Node node) {
        node.begun = true;
        final int mine = run;
        node.animator.addListener(new AnimatorListenerAdapter() {
            public void onAnimationEnd(Animator animation) {
                animation.removeListener(this);
                if (mine == run) {
                    node.ended = true;
                    advance();
                }
            }
        });
        node.animator.start();
    }

    public void cancel() {
        if (!started) {
            return;
        }
        ending = true;
        tell(2);
        for (int i = 0; i < nodes.size(); i++) {
            Node node = nodes.get(i);
            if (node.begun && !node.ended) {
                node.animator.cancel();
            }
        }
        started = false;
        ending = false;
        run++;
        tell(1);
    }

    public void end() {
        boolean fresh = !started;
        if (fresh) {
            started = true;
            tell(0);
        }
        ending = true;
        // 차례를 따라 모두 끝 값으로 보낸다.
        boolean moved = true;
        while (moved) {
            moved = false;
            for (int i = 0; i < nodes.size(); i++) {
                Node node = nodes.get(i);
                if (node.ended) {
                    continue;
                }
                boolean waiting = false;
                for (int j = 0; j < node.after.size(); j++) {
                    waiting |= !node.after.get(j).ended;
                }
                if (!waiting) {
                    node.begun = true;
                    node.ended = true;
                    node.animator.end();
                    moved = true;
                }
            }
        }
        started = false;
        ending = false;
        run++;
        tell(1);
    }

    public void pause() {
        super.pause();
        for (int i = 0; i < nodes.size(); i++) {
            nodes.get(i).animator.pause();
        }
    }

    public void resume() {
        super.resume();
        for (int i = 0; i < nodes.size(); i++) {
            nodes.get(i).animator.resume();
        }
    }

    public AnimatorSet clone() {
        // 묶음 안의 움직임까지 베끼지는 않는다: 같은 움직임들을 가리킨다.
        return (AnimatorSet) super.clone();
    }
}
