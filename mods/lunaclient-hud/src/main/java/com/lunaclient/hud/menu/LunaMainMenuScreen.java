package com.lunaclient.hud.menu;

import com.lunaclient.hud.hud.HudEditorScreen;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.screen.multiplayer.MultiplayerScreen;
import net.minecraft.client.gui.screen.option.OptionsScreen;
import net.minecraft.client.gui.screen.pack.PackScreen;
import net.minecraft.client.gui.screen.world.SelectWorldScreen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.text.Text;

public class LunaMainMenuScreen extends Screen {
    public LunaMainMenuScreen() {
        super(Text.literal("LunaClient"));
    }

    @Override
    protected void init() {
        int btnW = 220;
        int btnH = 26;
        int cx = width / 2 - btnW / 2;
        int y = height / 2 - 44;

        addDrawableChild(ButtonWidget.builder(Text.literal("Singleplayer"), b -> {
            if (client != null) client.setScreen(new SelectWorldScreen(this));
        }).dimensions(cx, y, btnW, btnH).build());

        addDrawableChild(ButtonWidget.builder(Text.literal("Multiplayer"), b -> {
            if (client != null) client.setScreen(new MultiplayerScreen(this));
        }).dimensions(cx, y + 32, btnW, btnH).build());

        addDrawableChild(ButtonWidget.builder(Text.literal("HUD Editor"), b -> {
            if (client != null) client.setScreen(new HudEditorScreen());
        }).dimensions(cx, y + 64, btnW, btnH).build());

        addDrawableChild(ButtonWidget.builder(Text.literal("Resource Packs"), b -> {
            if (client != null) {
                client.setScreen(new PackScreen(
                        client.getResourcePackManager(),
                        mgr -> {
                            client.options.refreshResourcePacks(mgr);
                            client.setScreen(this);
                        },
                        client.getResourcePackDir(),
                        Text.translatable("resourcePack.title")
                ));
            }
        }).dimensions(cx, y + 96, btnW, btnH).build());

        addDrawableChild(ButtonWidget.builder(Text.literal("Settings"), b -> {
            if (client != null) client.setScreen(new OptionsScreen(this, client.options));
        }).dimensions(cx, y + 128, (btnW / 2) - 4, btnH).build());

        addDrawableChild(ButtonWidget.builder(Text.literal("Quit Game"), b -> {
            if (client != null) client.scheduleStop();
        }).dimensions(cx + (btnW / 2) + 4, y + 128, (btnW / 2) - 4, btnH).build());
    }

    @Override
    public void render(DrawContext ctx, int mouseX, int mouseY, float delta) {
        ctx.fillGradient(0, 0, width, height, 0xF0080710, 0xF811101A);
        ctx.fill(0, 0, width, 3, 0xFF7545E8);
        ctx.drawCenteredTextWithShadow(textRenderer, "LUNACLIENT", width / 2, height / 2 - 96, 0xFFF6F4FC);
        ctx.drawCenteredTextWithShadow(textRenderer, "Beyond the Frame Limit.", width / 2, height / 2 - 78, 0xFF9994A8);
        if (client != null && client.getSession() != null) {
            String user = client.getSession().getUsername();
            ctx.drawTextWithShadow(textRenderer, user, width - textRenderer.getWidth(user) - 14, 14, 0xFFF6F4FC);
        }
        super.render(ctx, mouseX, mouseY, delta);
    }
}
