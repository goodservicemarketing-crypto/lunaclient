package com.lunaclient.hud.tracking;

import java.util.ArrayDeque;
import java.util.Deque;

public class CpsTracker {
    private final Deque<Long> leftClicks = new ArrayDeque<>();
    private final Deque<Long> rightClicks = new ArrayDeque<>();

    public void recordLeftClick() {
        leftClicks.addLast(System.currentTimeMillis());
    }

    public void recordRightClick() {
        rightClicks.addLast(System.currentTimeMillis());
    }

    private int pruneAndCount(Deque<Long> queue) {
        long cutoff = System.currentTimeMillis() - 1000L;
        while (!queue.isEmpty() && queue.peekFirst() < cutoff) {
            queue.pollFirst();
        }
        return queue.size();
    }

    public int getLeftCps() {
        return pruneAndCount(leftClicks);
    }

    public int getRightCps() {
        return pruneAndCount(rightClicks);
    }
}
