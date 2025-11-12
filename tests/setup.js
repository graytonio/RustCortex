// Mock marked.js
global.marked = {
    setOptions: jest.fn(),
    parse: jest.fn((content) => `<p>${content}</p>`)
};

// Mock highlight.js
global.hljs = {
    getLanguage: jest.fn((lang) => lang ? {} : null),
    highlight: jest.fn((code, options) => ({ value: `<span>${code}</span>` })),
    highlightAuto: jest.fn((code) => ({ value: `<span>${code}</span>` })),
    highlightElement: jest.fn()
};

// Mock fetch globally
global.fetch = jest.fn();

// Add TextEncoder/TextDecoder for Node environment
const { TextEncoder, TextDecoder } = require('util');
global.TextEncoder = TextEncoder;
global.TextDecoder = TextDecoder;

// Reset mocks before each test
beforeEach(() => {
    jest.clearAllMocks();
    global.fetch.mockClear();
});
