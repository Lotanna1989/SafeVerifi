import { StatusBar } from 'expo-status-bar';
import React, { useState } from 'react';
import { Alert, Linking, Modal, StyleSheet, Text, TouchableOpacity, View } from 'react-native';
import Scanner from '../../components/Scanner';
import XionService from '../../Services/XionService';
import zkTLSService from '../../Services/zkTLSService';

interface VerificationResult {
  productName: string;
  barcode: string;
  trustScore: number;
  isVerified: boolean;
  tokensEarned: number;
  txHash?: string;
  explorerUrl?: string;
  zkProofCount?: number;  // Number of zkTLS proofs generated
  verificationSources?: string[];  // List of sources that verified the product
}

// Demo product database
const demoProducts: { [key: string]: { name: string; manufacturer: string; isAuthentic: boolean } } = {
  '123456789012': { name: 'Aspirin 100mg', manufacturer: 'Bayer', isAuthentic: true },
  '987654321098': { name: 'Fake Viagra', manufacturer: 'Unknown', isAuthentic: false },
  '012345678905': { name: 'Tylenol 500mg', manufacturer: 'Johnson & Johnson', isAuthentic: true },
  '555666777888': { name: 'Suspicious Pills', manufacturer: 'Unknown', isAuthentic: false },
};

export default function HomeScreen() {
  const [tokens, setTokens] = useState<number>(0);
  const [lastScan, setLastScan] = useState<VerificationResult | null>(null);
  const [showScanner, setShowScanner] = useState<boolean>(false);
  const [verifying, setVerifying] = useState<boolean>(false);

  const handleScanComplete = async (barcode: string): Promise<void> => {
    setShowScanner(false);
    setVerifying(true);

    try {
      console.log('🚀 Starting SafeVerify process for barcode:', barcode);

      // Step 1: Get basic product info from demo database
      const product = demoProducts[barcode];
      const productName = product?.name || 'Unknown Product';

      console.log('📦 Product identified:', productName);

      // Step 2: Perform comprehensive verification with zkTLS
      console.log('🔍 Performing comprehensive verification with zkTLS...');
      const verificationData = await zkTLSService.performComprehensiveVerification(barcode, productName);

      // Step 3: Determine final results
      const trustScore = verificationData.trustScore;
      const isVerified = verificationData.overallResult === 'verified';
      const tokensEarned = isVerified ? 15 : (verificationData.overallResult === 'suspicious' ? 10 : 5);

      console.log('📊 Final Results:');
      console.log('   Trust Score:', trustScore);
      console.log('   Status:', verificationData.overallResult);
      console.log('   zkTLS Proofs:', verificationData.zkProofs.length);

      // Step 4: Record verification on XION blockchain
      console.log('🔗 Recording verification on XION blockchain...');
      const txHash = await XionService.recordVerification({
        productId: productName,
        barcode: barcode,
        trustScore: trustScore,
        timestamp: Date.now(),
        isVerified: isVerified
      });

      // Step 5: Mint reward tokens
      console.log('🪙 Minting reward tokens...');
      const userAddress = await XionService.authenticate();
      const tokenTxHash = await XionService.mintRewardTokens(
        userAddress, 
        tokensEarned, 
        `zkTLS_verification_${barcode}`
      );

      // Step 6: Create verification result
      const verificationResult: VerificationResult = {
        productName,
        barcode,
        trustScore,
        isVerified,
        tokensEarned,
        txHash,
        explorerUrl: XionService.getExplorerUrl(txHash),
        zkProofCount: verificationData.zkProofs.length,
        verificationSources: verificationData.sources
          .filter(s => s.isValid)
          .map(s => s.name)
      };
      
      setLastScan(verificationResult);
      setTokens(prevTokens => prevTokens + tokensEarned);
      setVerifying(false);

      // Step 7: Show comprehensive result alert
      const statusEmoji = isVerified ? '✅' : (verificationData.overallResult === 'suspicious' ? '⚠️' : '❌');
      const statusText = isVerified ? 'Product Verified' : (verificationData.overallResult === 'suspicious' ? 'Suspicious Product' : 'Cannot Verify');

      Alert.alert(
        `${statusEmoji} ${statusText}`,
        `Product: ${productName}\nBarcode: ${barcode}\nTrust Score: ${trustScore}%\nzkTLS Proofs: ${verificationData.zkProofs.length}\nVerified Sources: ${verificationResult.verificationSources?.join(', ') || 'None'}\nTokens Earned: +${tokensEarned}\n\n🔗 Recorded on XION Blockchain\nTX: ${txHash.substring(0, 16)}...`,
        [
          { text: 'View on Explorer', onPress: () => Linking.openURL(verificationResult.explorerUrl!) },
          { text: 'OK' }
        ]
      );

    } catch (error) {
      console.error('❌ Verification failed:', error);
      setVerifying(false);
      Alert.alert('Error', 'Failed to verify product. Please try again.');
    }
  };

  const startScanning = (): void => {
    setShowScanner(true);
  };

  const closeScanner = (): void => {
    setShowScanner(false);
  };

  return (
    <View style={styles.container}>
      <StatusBar style="auto" />
      
      {/* Header */}
      <View style={styles.header}>
        <Text style={styles.title}>SafeVerify</Text>
        <Text style={styles.subtitle}>Verify Products • Earn Tokens • Stay Safe</Text>
      </View>

      {/* Token Balance */}
      <View style={styles.tokenContainer}>
        <Text style={styles.tokenLabel}>Your VERIFY Tokens</Text>
        <Text style={styles.tokenAmount}>{tokens}</Text>
      </View>

      {/* Main Action */}
      <View style={styles.mainAction}>
        {verifying ? (
          <View style={styles.verifyingContainer}>
            <Text style={styles.verifyingText}>🔍 Verifying with zkTLS...</Text>
            <Text style={styles.verifyingSubtext}>Checking FDA database & blockchain</Text>
          </View>
        ) : (
          <TouchableOpacity style={styles.scanButton} onPress={startScanning}>
            <Text style={styles.scanButtonText}>📷 Verify with zkTLS</Text>
          </TouchableOpacity>
        )}
      </View>

      {/* Last Scan Result */}
      {lastScan && (
        <View style={styles.resultContainer}>
          <Text style={styles.resultTitle}>
            {lastScan.isVerified ? '✅ Verified Safe' : '⚠️ Cannot Verify'}
          </Text>
          <Text style={styles.resultDetails}>Product: {lastScan.productName}</Text>
          <Text style={styles.resultDetails}>Barcode: {lastScan.barcode}</Text>
          <Text style={styles.resultDetails}>Trust Score: {lastScan.trustScore}%</Text>
          
          {/* zkTLS Info */}
          {lastScan.zkProofCount && (
            <Text style={styles.resultDetails}>
              zkTLS Proofs: {lastScan.zkProofCount} generated
            </Text>
          )}
          
          {lastScan.verificationSources && lastScan.verificationSources.length > 0 && (
            <Text style={styles.resultDetails}>
              Verified by: {lastScan.verificationSources.join(', ')}
            </Text>
          )}
          
          <Text style={styles.tokenEarned}>+{lastScan.tokensEarned} VERIFY tokens earned!</Text>
          
          {/* Blockchain Info */}
          {lastScan.txHash && (
            <View style={styles.blockchainInfo}>
              <Text style={styles.blockchainTitle}>🔗 Blockchain Record:</Text>
              <Text style={styles.txHash}>TX: {lastScan.txHash.substring(0, 16)}...</Text>
              <TouchableOpacity 
                style={styles.explorerButton} 
                onPress={() => Linking.openURL(lastScan.explorerUrl!)}
              >
                <Text style={styles.explorerButtonText}>View on Explorer</Text>
              </TouchableOpacity>
            </View>
          )}
        </View>
      )}

      {/* Demo Instructions */}
      <View style={styles.instructionsContainer}>
        <Text style={styles.instructionsTitle}>🔒 zkTLS Verification Sources:</Text>
        <Text style={styles.instructionsText}>• FDA Drug Database (50 points)</Text>
        <Text style={styles.instructionsText}>• Manufacturer APIs (40 points)</Text>
        <Text style={styles.instructionsText}>• OpenFoodFacts (10 points)</Text>
        <Text style={styles.instructionsText}>• Trust Score: 70+ = Verified ✅</Text>
        <Text style={styles.instructionsText}>• All data cryptographically proven</Text>
      </View>

      {/* Footer */}
      <View style={styles.footer}>
        <Text style={styles.footerText}>Powered by XION Blockchain & zkTLS</Text>
        <Text style={styles.footerText}>🔒 Cryptographic proofs • 🔗 On-chain verification</Text>
      </View>

      {/* Scanner Modal */}
      <Modal visible={showScanner} animationType="slide">
        <Scanner onScanComplete={handleScanComplete} onClose={closeScanner} />
      </Modal>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#f5f5f5',
    paddingTop: 50,
    paddingHorizontal: 20,
  },
  header: {
    alignItems: 'center',
    marginBottom: 30,
  },
  title: {
    fontSize: 32,
    fontWeight: 'bold',
    color: '#2c3e50',
    marginBottom: 5,
  },
  subtitle: {
    fontSize: 16,
    color: '#7f8c8d',
    textAlign: 'center',
  },
  tokenContainer: {
    backgroundColor: '#3498db',
    borderRadius: 15,
    padding: 20,
    alignItems: 'center',
    marginBottom: 30,
  },
  tokenLabel: {
    fontSize: 16,
    color: 'white',
    marginBottom: 5,
  },
  tokenAmount: {
    fontSize: 36,
    fontWeight: 'bold',
    color: 'white',
  },
  mainAction: {
    alignItems: 'center',
    marginBottom: 30,
  },
  scanButton: {
    backgroundColor: '#27ae60',
    paddingVertical: 20,
    paddingHorizontal: 40,
    borderRadius: 25,
    elevation: 3,
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.25,
    shadowRadius: 3.84,
  },
  scanButtonText: {
    fontSize: 18,
    color: 'white',
    fontWeight: 'bold',
  },
  verifyingContainer: {
    alignItems: 'center',
    padding: 20,
  },
  verifyingText: {
    fontSize: 18,
    color: '#3498db',
    fontWeight: 'bold',
  },
  verifyingSubtext: {
    fontSize: 14,
    color: '#7f8c8d',
    marginTop: 5,
  },
  resultContainer: {
    backgroundColor: 'white',
    borderRadius: 10,
    padding: 20,
    marginBottom: 20,
    elevation: 2,
    shadowOffset: { width: 0, height: 1 },
    shadowOpacity: 0.22,
    shadowRadius: 2.22,
  },
  resultTitle: {
    fontSize: 20,
    fontWeight: 'bold',
    marginBottom: 10,
    color: '#27ae60',
  },
  resultDetails: {
    fontSize: 16,
    color: '#2c3e50',
    marginBottom: 5,
  },
  tokenEarned: {
    fontSize: 16,
    color: '#f39c12',
    fontWeight: 'bold',
    marginTop: 10,
  },
  blockchainInfo: {
    marginTop: 15,
    padding: 10,
    backgroundColor: '#f8f9fa',
    borderRadius: 8,
    borderWidth: 1,
    borderColor: '#3498db',
  },
  blockchainTitle: {
    fontSize: 14,
    fontWeight: 'bold',
    color: '#2c3e50',
    marginBottom: 5,
  },
  txHash: {
    fontSize: 12,
    color: '#7f8c8d',
    fontFamily: 'monospace',
    marginBottom: 10,
  },
  explorerButton: {
    backgroundColor: '#3498db',
    paddingVertical: 8,
    paddingHorizontal: 15,
    borderRadius: 5,
    alignSelf: 'flex-start',
  },
  explorerButtonText: {
    fontSize: 12,
    color: 'white',
    fontWeight: 'bold',
  },
  instructionsContainer: {
    backgroundColor: '#ecf0f1',
    borderRadius: 10,
    padding: 15,
    marginBottom: 20,
  },
  instructionsTitle: {
    fontSize: 16,
    fontWeight: 'bold',
    color: '#2c3e50',
    marginBottom: 10,
  },
  instructionsText: {
    fontSize: 14,
    color: '#7f8c8d',
    marginBottom: 3,
  },
  footer: {
    alignItems: 'center',
    marginTop: 'auto',
    paddingBottom: 20,
  },
  footerText: {
    fontSize: 12,
    color: '#95a5a6',
    textAlign: 'center',
  },
});