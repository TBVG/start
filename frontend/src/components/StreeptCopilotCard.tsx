import React from 'react';
import { ProductIntelligenceResponse } from '../navigation/productIntelligence';
import './StreeptCopilotCard.css';

interface Props {
  intelligence: ProductIntelligenceResponse | null;
}

const StreeptCopilotCard: React.FC<Props> = ({ intelligence }) => {
  if (!intelligence) return null;
  return (
    <div className={`streept-copilot streept-copilot--${intelligence.urgency}`} role="status" aria-live="polite">
      <div className="streept-copilot-icon" aria-hidden="true">✦</div>
      <div className="streept-copilot-copy">
        <strong>{intelligence.message}</strong>
        {intelligence.secondary_message && <span>{intelligence.secondary_message}</span>}
        <small>{Math.round(intelligence.confidence * 100)}% confidence · {intelligence.privacy.cloud_learning_required ? 'cloud-assisted' : 'privacy-first'}</small>
      </div>
      {intelligence.show_immersive_scene && <span className="streept-copilot-scene">3D</span>}
    </div>
  );
};

export default StreeptCopilotCard;
