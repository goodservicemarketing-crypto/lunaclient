package com.lunaclient.hud.hud;

import com.lunaclient.hud.LunaClientMod;
import com.lunaclient.hud.config.HudConfig;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.font.TextRenderer;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.network.PlayerListEntry;
import net.minecraft.util.math.BlockPos;

import java.util.Map;

public class HudManager {
    private static final int BG_RGB = 0x11101A;

    public static void renderAll(DrawContext ctx) {
        MinecraftClient mc = MinecraftClient.getInstance();
        if (mc.player == null || mc.options.hudHidden) return;

        HudConfig cfg = LunaClientMod.getConfig();
        TextRenderer tr = mc.textRenderer;

        for (Map.Entry<String, HudConfig.ModuleState> entry : cfg.modules.entrySet()) {
            String key = entry.getKey();
            HudConfig.ModuleState state = entry.getValue();
            if (!state.enabled) continue;

            String text = resolveText(mc, key);
            if (text == null || text.isEmpty()) continue;

            int alpha = (int) (Math.max(0.05f, Math.min(1f, state.opacity)) * 255);
            int bg = (alpha << 24) | BG_RGB;
            int w = tr.getWidth(text) + 10;
            int h = tr.fontHeight + 6;
            ctx.fill(state.x, state.y, state.x + w, state.y + h, bg);
            ctx.fill(state.x, state.y, state.x + 2, state.y + h, 0xFF000000 | cfg.accentColor);
            ctx.drawTextWithShadow(tr, text, state.x + 6, state.y + 3, 0xFF000000 | state.textColor);
        }
    }

    public static String resolveText(MinecraftClient mc, String key) {
        if (mc.player == null) return key.toUpperCase();
        BlockPos pos = mc.player.getBlockPos();
        return switch (key) {
            case "fps" -> mc.getCurrentFps() + " FPS";
            case "cps" -> LunaClientMod.CPS.getLeftCps() + " | " + LunaClientMod.CPS.getRightCps() + " CPS";
            case "coordinates" -> String.format("XYZ: %d / %d / %d", pos.getX(), pos.getY(), pos.getZ());
            case "direction" -> mc.player.getHorizontalFacing().asString().toUpperCase();
            case "ping" -> {
                if (mc.getNetworkHandler() == null) yield "Ping: --";
                PlayerListEntry entry = mc.getNetworkHandler().getPlayerListEntry(mc.player.getUuid());
                yield (entry != null ? entry.getLatency() : 0) + " ms";
            }
            case "sprint" -> mc.player.isSprinting() ? "[Sprinting]" : "[Walk]";
            case "keystrokes" -> (mc.options.forwardKey.isPressed() ? "W " : "· ")
                    + (mc.options.leftKey.isPressed() ? "A " : "· ")
                    + (mc.options.backKey.isPressed() ? "S " : "· ")
                    + (mc.options.rightKey.isPressed() ? "D" : "·");
            default -> key.toUpperCase();
        };
    }
}
