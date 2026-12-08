import { Column, Entity } from 'typeorm';
import { CommonEntity } from '../../common/libraries/common.entity';

@Entity('items')
export class ItemEntity extends CommonEntity {
    @Column()
    name: string;

    @Column({ type: 'decimal' })
    price: Decimal;

    @Column({ nullable: true })
    stock: number;

    @Column({ type: 'jsonb', nullable: true })
    attributes: Record<string, any>;
}
