import { DarkTheme, DefaultTheme, ThemeProvider } from '@react-navigation/native';
import { Stack } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import React from 'react';
import 'react-native-reanimated';

import { useColorScheme } from '@/hooks/use-color-scheme';

// XION imports - commented out for now to avoid build issues
// import { AbstraxionContextProvider } from '@burnt-labs/abstraxion-react-native';

export const unstable_settings = {
  anchor: '(tabs)',
};

export default function RootLayout() {
  const colorScheme = useColorScheme();

  // XION configuration - will be used when we enable real XION integration
  const xionConfig = {
    restUrl: 'https://api.xion-testnet-1.burnt.com',
    rpcUrl: 'https://rpc.xion-testnet-1.burnt.com',
    chainId: 'xion-testnet-1',
    chainName: 'XION Testnet',
  };

  return (
    // For now, we'll use the basic layout. When ready for production:
    // <AbstraxionContextProvider config={xionConfig}>
    <ThemeProvider value={colorScheme === 'dark' ? DarkTheme : DefaultTheme}>
      <Stack>
        <Stack.Screen name="(tabs)" options={{ headerShown: false }} />
        <Stack.Screen name="modal" options={{ presentation: 'modal' }} />
      </Stack>
      <StatusBar style="auto" />
    </ThemeProvider>
    // </AbstraxionContextProvider>
  );
}