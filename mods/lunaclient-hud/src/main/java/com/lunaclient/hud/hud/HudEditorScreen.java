package com.lunaclient.hud.hud;

import com.lunaclient.hud.LunaClientMod;
import com.lunaclient.hud.config.HudConfig;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.text.Text;

import java.util.Map;

public class HudEditorScreen extends Screen {
    private String draggingKey = null;
    private int dragOffsetX = 0;
    private int dragOffsetY = 0;

    public HudEditorScreen() {
        super(Text.literal("LunaClient HUD Editor"));
    }

    @Override
    protected void init() {
        addDrawableChild(ButtonWidget.builder(Text.literal("Save & Close"), btn -> {
            LunaClientMod.getConfig().save();
            close();
        }).dimensions(width / 2 - 104, height - 34, 100, 22).build());

        addDrawableChild(ButtonWidget.builder(Text.literal("Reset Layout"), btn -> {
            HudConfig def = HudConfig.createDefault();
            LunaClientMod.getConfig().modules = def.modules;
            LunaClientMod.getConfig().save();
        }).dimensions(width / 2 + 4, height - 34, 100, 22).build());
    }

    @Override
    public void render(DrawContext ctx, int mouseX, int mouseY, float delta) {
        ctx.fill(0, 0, width, height, 0x66080710);
        HudConfig cfg = LunaClientMod.getConfig();
        for (Map.Entry<String, HudConfig.ModuleState> e : cfg.modules.entrySet()) {
            HudConfig.ModuleState st = e.getValue();
            if (!st.enabled) continue;
            String label = e.getKey().toUpperCase();
            int w = textRenderer.getWidth(label) + 16;
            int h = textRenderer.fontHeight + 8;
            ctx.fill(st.x, st.y, st.x + w, st.y + h, 0xCC191624);
            ctx.drawBorder(st.x, st.y, w, h, 0xFF9A69FF);
            ctx.drawTextWithShadow(textRenderer, label, st.x + 8, st.y + 4, 0xFFF6F4FC);
        }
        ctx.drawCenteredTextWithShadow(textRenderer, "Drag HUD modules to reposition", width / 2, 14, 0xFFF6F4FC);
        super.render(ctx, mouseX, mouseY, delta);
    }

    @Override
    public boolean mouseClicked(double mouseX, double mouseY, int button) {
        if (super.mouseClicked(mouseX, mouseY, button)) return true;
        HudConfig cfg = LunaClientMod.getConfig();
        for (Map.Entry<String, HudConfig.ModuleState> e : cfg.modules.entrySet()) {
            HudConfig.ModuleState st = e.getValue();
            if (!st.enabled) continue;
            int w = textRenderer.getWidth(e.getKey().toUpperCase()) + 16;
            int h = textRenderer.fontHeight + 8;
            if (mouseX >= st.x && mouseX <= st.x + w && mouseY >= st.y && mouseY <= st.y + h) {
                draggingKey = e.getKey();
                dragOffsetX = (int) mouseX - st.x;
                dragOffsetY = (int) mouseY - st.y;
                return true;
            }
        }
        return false;
    }

    @Override
    public boolean mouseDragged(double mouseX, double mouseY, int button, double dx, double dy) {
        if (draggingKey != null) {
            HudConfig.ModuleState st = LunaClientMod.getConfig().modules.get(draggingKey);
            if (st != null) {
                st.x = Math.max(0, (int) mouseX - dragOffsetX);
                st.y = Math.max(0, (int) mouseY - dragOffsetY);
                return true;
            }
        }
        return super.mouseDragged(mouseX, mouseY, button, dx, dy);
    }

    @Override
    public boolean mouseReleased(double mouseX, double mouseY, int button) {
        draggingKey = null;
        return super.mouseReleased(mouseX, mouseY, button);
    }
}
