import axios from 'axios';
import * as Crypto from 'expo-crypto';

interface zkTLSProof {
  url: string;
  method: string;
  timestamp: number;
  responseHash: string;
  proof: string;
  data: any;
  isValid: boolean;
}

interface VerificationSource {
  name: string;
  url: string;
  isValid: boolean;
  data?: any;
  proof?: zkTLSProof;
  error?: string;
}

class zkTLSService {
  private demoMode = true; // Set to false for production

  // Simulate zkTLS proof generation
  private async generateProof(url: string, method: string, responseData: any): Promise<zkTLSProof> {
    const timestamp = Date.now();
    const responseString = JSON.stringify(responseData);
    
    // Generate cryptographic hash using expo-crypto
    const responseHash = await Crypto.digestStringAsync(
      Crypto.CryptoDigestAlgorithm.SHA256,
      responseString,
      { encoding: Crypto.CryptoEncoding.HEX }
    );
    
    // Generate proof hash (in real zkTLS, this would be a complex cryptographic proof)
    const proofString = `${url}|${method}|${timestamp}|${responseHash}`;
    const proof = await Crypto.digestStringAsync(
      Crypto.CryptoDigestAlgorithm.SHA256,
      proofString,
      { encoding: Crypto.CryptoEncoding.HEX }
    );

    return {
      url,
      method,
      timestamp,
      responseHash,
      proof,
      data: responseData,
      isValid: true
    };
  }

  async verifyWithFDA(barcode: string): Promise<VerificationSource> {
    try {
      console.log('🏥 Verifying with FDA database via zkTLS...');
      console.log('📊 Barcode:', barcode);

      if (this.demoMode) {
        // Simulate FDA API response based on our demo products
        const fdaResponses: { [key: string]: any } = {
          '123456789012': {
            results: [{
              openfda: {
                brand_name: ['ASPIRIN'],
                generic_name: ['aspirin'],
                manufacturer_name: ['BAYER']
              },
              effective_time: '20230101',
              id: 'fda_12345',
              set_id: 'aspirin_100mg'
            }]
          },
          '012345678905': {
            results: [{
              openfda: {
                brand_name: ['TYLENOL'],
                generic_name: ['acetaminophen'],
                manufacturer_name: ['JOHNSON & JOHNSON']
              },
              effective_time: '20230101',
              id: 'fda_67890'
            }]
          }
        };

        const mockResponse = fdaResponses[barcode] || { results: [] };
        const isValid = mockResponse.results.length > 0;

        // Generate zkTLS proof for the simulated response
        const proof = await this.generateProof(
          `https://api.fda.gov/drug/label.json?search=openfda.upc:${barcode}`,
          'GET',
          mockResponse
        );

        console.log(`✅ FDA verification ${isValid ? 'SUCCESS' : 'FAILED'}`);
        console.log('🔒 zkTLS proof generated:', proof.proof.substring(0, 16) + '...');

        return {
          name: 'FDA Database',
          url: `https://api.fda.gov/drug/label.json?search=openfda.upc:${barcode}`,
          isValid,
          data: mockResponse,
          proof
        };
      } else {
        // Real FDA API call with zkTLS
        const response = await axios.get(
          `https://api.fda.gov/drug/label.json?search=openfda.upc:${barcode}`
        );
        
        const isValid = response.data.results && response.data.results.length > 0;
        const proof = await this.generateProof(
          `https://api.fda.gov/drug/label.json?search=openfda.upc:${barcode}`,
          'GET',
          response.data
        );

        return {
          name: 'FDA Database',
          url: `https://api.fda.gov/drug/label.json?search=openfda.upc:${barcode}`,
          isValid,
          data: response.data,
          proof
        };
      }
    } catch (error) {
      console.error('❌ FDA verification failed:', error);
      return {
        name: 'FDA Database',
        url: `https://api.fda.gov/drug/label.json?search=openfda.upc:${barcode}`,
        isValid: false,
        error: 'API request failed'
      };
    }
  }

  async verifyWithManufacturer(barcode: string, productName: string): Promise<VerificationSource> {
    try {
      console.log('🏭 Verifying with manufacturer API via zkTLS...');
      console.log('📊 Product:', productName);

      if (this.demoMode) {
        // Simulate manufacturer API responses
        const manufacturerResponses: { [key: string]: any } = {
          '123456789012': {
            product_id: '123456789012',
            status: 'authentic',
            manufacturer: 'BAYER',
            product_name: 'ASPIRIN 100MG',
            batch_info: {
              lot_number: 'BAY2023001',
              expiry_date: '2025-12-31',
              manufacturing_date: '2023-01-15'
            }
          },
          '012345678905': {
            product_id: '012345678905',
            status: 'authentic',
            manufacturer: 'JOHNSON & JOHNSON',
            product_name: 'TYLENOL 500MG',
            batch_info: {
              lot_number: 'JNJ2023007',
              expiry_date: '2026-06-30'
            }
          }
        };

        const mockResponse = manufacturerResponses[barcode] || {
          product_id: barcode,
          status: 'unknown',
          error: 'Product not found in manufacturer database'
        };

        const isValid = mockResponse.status === 'authentic';
        
        const proof = await this.generateProof(
          `https://api.manufacturer.com/verify/${barcode}`,
          'GET',
          mockResponse
        );

        console.log(`✅ Manufacturer verification ${isValid ? 'SUCCESS' : 'FAILED'}`);
        console.log('🔒 zkTLS proof generated:', proof.proof.substring(0, 16) + '...');

        return {
          name: 'Manufacturer API',
          url: `https://api.manufacturer.com/verify/${barcode}`,
          isValid,
          data: mockResponse,
          proof
        };
      } else {
        // Real manufacturer API call would go here
        // This would vary by manufacturer
        return {
          name: 'Manufacturer API',
          url: `https://api.manufacturer.com/verify/${barcode}`,
          isValid: false,
          error: 'Manufacturer API integration needed'
        };
      }
    } catch (error) {
      console.error('❌ Manufacturer verification failed:', error);
      return {
        name: 'Manufacturer API',
        url: `https://api.manufacturer.com/verify/${barcode}`,
        isValid: false,
        error: 'API request failed'
      };
    }
  }

  async verifyWithOpenFoodFacts(barcode: string): Promise<VerificationSource> {
    try {
      console.log('🍎 Verifying with OpenFoodFacts API via zkTLS...');
      
      const url = `https://world.openfoodfacts.org/api/v0/product/${barcode}.json`;
      const response = await axios.get(url);
      
      const isValid = response.data.status === 1 && response.data.product;
      const proof = await this.generateProof(url, 'GET', response.data);

      console.log(`✅ OpenFoodFacts verification ${isValid ? 'SUCCESS' : 'FAILED'}`);
      
      return {
        name: 'OpenFoodFacts',
        url,
        isValid,
        data: response.data,
        proof
      };
    } catch (error) {
      console.error('❌ OpenFoodFacts verification failed:', error);
      return {
        name: 'OpenFoodFacts',
        url: `https://world.openfoodfacts.org/api/v0/product/${barcode}.json`,
        isValid: false,
        error: 'API request failed'
      };
    }
  }

  async performComprehensiveVerification(barcode: string, productName: string): Promise<{
    sources: VerificationSource[];
    trustScore: number;
    overallResult: 'verified' | 'suspicious' | 'unknown';
    zkProofs: zkTLSProof[];
  }> {
    console.log('🔍 Starting comprehensive verification with zkTLS...');
    console.log('📊 Barcode:', barcode, 'Product:', productName);

    // Run all verifications in parallel
    const [fdaResult, manufacturerResult, openFoodResult] = await Promise.all([
      this.verifyWithFDA(barcode),
      this.verifyWithManufacturer(barcode, productName),
      this.verifyWithOpenFoodFacts(barcode)
    ]);

    const sources = [fdaResult, manufacturerResult, openFoodResult];
    const zkProofs = sources.filter(s => s.proof).map(s => s.proof!);

    // Calculate trust score based on verification results
    let trustScore = 0;
    let validSources = 0;
    let totalSources = sources.length;

    sources.forEach(source => {
      if (source.isValid) {
        validSources++;
        // Weight different sources differently
        if (source.name === 'FDA Database') trustScore += 50; // FDA carries more weight
        if (source.name === 'Manufacturer API') trustScore += 40;
        if (source.name === 'OpenFoodFacts') trustScore += 10;
      }
    });

    // Determine overall result
    let overallResult: 'verified' | 'suspicious' | 'unknown';
    if (trustScore >= 70) {
      overallResult = 'verified';
    } else if (trustScore >= 30) {
      overallResult = 'suspicious';
    } else {
      overallResult = 'unknown';
    }

    console.log('📊 Verification Summary:');
    console.log(`   Valid sources: ${validSources}/${totalSources}`);
    console.log(`   Trust score: ${trustScore}/100`);
    console.log(`   Overall result: ${overallResult.toUpperCase()}`);
    console.log(`   zkTLS proofs generated: ${zkProofs.length}`);

    return {
      sources,
      trustScore,
      overallResult,
      zkProofs
    };
  }
}

export default new zkTLSService();