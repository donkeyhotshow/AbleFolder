const { getDefaultConfig } = require('expo/metro-config');

const config = getDefaultConfig(__dirname);
config.resolver.unstable_conditionsByPlatform = {
  ...config.resolver.unstable_conditionsByPlatform,
  web: [...config.resolver.unstable_conditionsByPlatform.web, 'react-native'],
};

module.exports = config;
