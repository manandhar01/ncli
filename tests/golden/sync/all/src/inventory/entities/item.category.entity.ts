import { Column, Entity } from 'typeorm';

@Entity("item_categories")
export class ItemCategoryEntity {
    @Column()
    label: string;
}
