package com.lunaclient.hud;

import com.lunaclient.hud.config.HudConfig;
import com.lunaclient.hud.hud.HudEditorScreen;
import com.lunaclient.hud.tracking.CpsTracker;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import org.lwjgl.glfw.GLFW;

public class LunaClientMod implements ClientModInitializer {
    public static final String MOD_ID = "lunaclient";
    public static final CpsTracker CPS = new CpsTracker();
    private static HudConfig config;
    private static KeyBinding openHudEditorKey;

    public static HudConfig getConfig() {
        if (config == null) {
            config = HudConfig.load();
        }
        return config;
    }

    @Override
    public void onInitializeClient() {
        config = HudConfig.load();
        openHudEditorKey = KeyBindingHelper.registerKeyBinding(new KeyBinding(
                "key.lunaclient.hud_editor",
                InputUtil.Type.KEYSYM,
                GLFW.GLFW_KEY_RIGHT_SHIFT,
                "category.lunaclient"
        ));

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openHudEditorKey.wasPressed()) {
                if (client.currentScreen == null) {
                    client.setScreen(new HudEditorScreen());
                }
            }
        });
    }
}
