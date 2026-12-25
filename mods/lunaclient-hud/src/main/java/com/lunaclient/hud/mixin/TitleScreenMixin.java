package com.lunaclient.hud.mixin;

import com.lunaclient.hud.LunaClientMod;
import com.lunaclient.hud.menu.LunaMainMenuScreen;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.screen.TitleScreen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(TitleScreen.class)
public class TitleScreenMixin {
    @Inject(method = "init", at = @At("HEAD"), cancellable = true)
    private void lunaclient$replaceTitleScreen(CallbackInfo ci) {
        if (!LunaClientMod.getConfig().customMainMenuEnabled) return;
        MinecraftClient mc = MinecraftClient.getInstance();
        if (mc != null && !(mc.currentScreen instanceof LunaMainMenuScreen)) {
            mc.setScreen(new LunaMainMenuScreen());
            ci.cancel();
        }
    }
}
