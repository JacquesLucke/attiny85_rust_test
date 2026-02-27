avr-objcopy -O ihex -R .eeprom embedded_rust_test.elf firmware.hex

avrdude -c usbasp -p t85 -U flash:w:firmware.hex:i -B 32
