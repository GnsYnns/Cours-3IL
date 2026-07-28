#include "4-1-huffman.h"

int main() {
    decoder("10001", creerArbreHuffmanSimple());
    decoder("01111000101", creerArbreHuffman("huffman"));
    return 0;
}