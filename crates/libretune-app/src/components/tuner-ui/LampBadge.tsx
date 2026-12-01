// HaniCore fork (owner 2026-11-30): the ECU's warning lamps at the top right,
// as large badges. They follow the lamp itself (so a blinking lamp blinks
// here too); a click opens the trouble-code view.
//
// Channels (HaniCore .ini): celState bit 8 = check-engine lamp ON, bit 11 =
// EPC lamp ON (firmware that publishes it); dtcActiveN / dtcStoredN = codes.
// Nothing is shown when the connected ECU has no celState channel.
import { useChannelValue } from '../../stores/realtimeStore';
import './LampBadge.css';

export function LampBadge({ connected, onOpen }: { connected: boolean; onOpen: () => void }) {
  const cel = useChannelValue('celState', NaN);
  const active = useChannelValue('dtcActiveN', 0);
  const stored = useChannelValue('dtcStoredN', 0);
  if (!connected || Number.isNaN(cel)) return null;

  const celOn = (cel & 256) !== 0;
  const epcOn = (cel & 2048) !== 0;
  // stored = confirmed since the last clear, which already holds the active
  // ones (owner 2026-12-01: 4 active showed as CEL 8): active first, else history
  const codes = (active || 0) > 0 ? active : (stored || 0);
  const title = codes > 0
    ? `${active || 0} active / ${stored || 0} stored trouble codes - click to open`
    : 'No trouble codes - click to open';

  return (
    <div className="lamp-badges" title={title}>
      <button
        type="button"
        className={`lamp-badge lamp-cel${celOn ? ' lamp-on' : ''}${!celOn && codes > 0 ? ' lamp-codes' : ''}`}
        onClick={onOpen}
      >
        CEL{codes > 0 ? <span className="lamp-count">{codes}</span> : null}
      </button>
      <button
        type="button"
        className={`lamp-badge lamp-epc${epcOn ? ' lamp-on' : ''}`}
        onClick={onOpen}
      >
        EPC
      </button>
    </div>
  );
}
